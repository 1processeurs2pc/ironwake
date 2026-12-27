//! Combat : résolution des tirs hitscan (joueur et ennemis), dégâts au joueur,
//! santé et réapparition des cibles d'entraînement.

use bevy::prelude::*;
use ironwake_core::{WeaponId, builtin_enemy_spec, collision::Aabb, health::Health as CoreHealth};

use crate::{
    app_state::{GameOver, gameplay_active},
    assets::WeaponCatalogue,
    enemies::{DUMMY_RESPAWN_SECS, Enemy, EnemyKilled, TargetDummy},
    level::CurrentArena,
    player::Player,
    stats::RunStats,
};

/// Points de vie d'une entité de jeu (enveloppe le type du noyau pour en faire
/// un composant ECS ; `Deref`/`DerefMut` donnent accès à ses méthodes).
#[derive(Component, Debug, Deref, DerefMut)]
pub struct Vitals(pub CoreHealth);

/// Boîte touchable par les tirs (cible d'entraînement ou ennemi).
///
/// `center` est le décalage local entre la translation de l'entité et le centre
/// de la boîte : les cibles d'entraînement ont leur translation au centre
/// (`center = ZERO`), les ennemis ont leur translation aux pieds
/// (`center = (0, hauteur / 2, 0)`).
#[derive(Component, Debug, Clone, Copy)]
pub struct Hurtbox {
    pub half_extents: Vec3,
    pub center: Vec3,
}

/// Message émis par `weapons.rs` quand une arme tire : un rayon par projectile.
#[derive(Message, Debug, Clone)]
pub struct ShotsFired {
    pub weapon: WeaponId,
    /// Position de la caméra au moment du tir.
    pub origin: Vec3,
    /// Direction de chaque projectile (1 pour une balle, 8 pour le fusil à pompe).
    pub directions: Vec<Vec3>,
}

/// Message émis quand un projectile du joueur touche une cible.
#[derive(Message, Debug, Clone, Copy)]
pub struct HitConfirmed {
    pub target: Entity,
    /// Vrai si ce coup a tué la cible.
    pub killed: bool,
    /// Point d'impact dans le monde.
    pub point: Vec3,
}

/// Message émis par un ennemi tireur : projectile hitscan vers le joueur.
#[derive(Message, Debug, Clone, Copy)]
pub struct EnemyShotFired {
    /// Position de départ du projectile (épaules de l'ennemi).
    pub origin: Vec3,
    /// Direction normalisée.
    pub direction: Vec3,
    /// Dégâts si le projectile touche le joueur.
    pub damage: f32,
    /// Portée maximale, en mètres.
    pub range: f32,
}

/// Message émis quand le joueur perd des points de vie.
#[derive(Message, Debug, Clone, Copy)]
pub struct PlayerDamaged {
    /// Dégâts réellement appliqués.
    pub amount: f32,
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ShotsFired>()
            .add_message::<HitConfirmed>()
            .add_message::<EnemyShotFired>()
            .add_message::<PlayerDamaged>()
            .add_systems(
                Update,
                (
                    resolve_shots,
                    resolve_enemy_shots,
                    tick_dummy_respawn,
                    check_player_death,
                )
                    .run_if(gameplay_active),
            );
    }
}

/// Résout chaque projectile du joueur : mur le plus proche, puis cible vivante
/// (cible d'entraînement ou ennemi) la plus proche avant ce mur.
/// Les murs bloquent les tirs : une cible derrière un mur n'est jamais touchée.
fn resolve_shots(
    mut shots: MessageReader<ShotsFired>,
    catalogue: Res<WeaponCatalogue>,
    arena: Res<CurrentArena>,
    mut targets: Query<(
        Entity,
        &mut Transform,
        &Hurtbox,
        &mut Vitals,
        Option<&mut TargetDummy>,
        Option<&Enemy>,
    )>,
    mut hits: MessageWriter<HitConfirmed>,
    mut kills: MessageWriter<EnemyKilled>,
    mut stats: ResMut<RunStats>,
) {
    for shot in shots.read() {
        let spec = catalogue.get(shot.weapon);

        for &direction in &shot.directions {
            // Distance du premier obstacle du décor.
            let wall_distance = arena
                .colliders
                .iter()
                .filter_map(|collider| collider.ray_hit(shot.origin, direction, spec.range_m))
                .map(|hit| hit.distance)
                .fold(f32::INFINITY, f32::min);

            // Cible vivante la plus proche, avant le décor.
            let mut nearest: Option<(Entity, f32)> = None;
            for (entity, transform, hurtbox, vitals, dummy, _enemy) in targets.iter() {
                if dummy.is_some_and(|dummy| dummy.dead) {
                    continue;
                }
                if !vitals.is_alive() {
                    continue;
                }
                let bounds = Aabb::from_center_half_extents(
                    transform.translation + hurtbox.center,
                    hurtbox.half_extents,
                );
                if let Some(hit) = bounds.ray_hit(shot.origin, direction, spec.range_m) {
                    if hit.distance < wall_distance
                        && nearest.is_none_or(|(_, best)| hit.distance < best)
                    {
                        nearest = Some((entity, hit.distance));
                    }
                }
            }

            let Some((entity, distance)) = nearest else {
                continue;
            };
            let Ok((_, mut transform, _, mut vitals, mut dummy, enemy)) = targets.get_mut(entity)
            else {
                continue;
            };

            let result = vitals.apply_damage(spec.damage_at(distance));
            if result.dealt > 0.0 {
                stats.pellets_hit = stats.pellets_hit.saturating_add(1);
            }
            hits.write(HitConfirmed {
                target: entity,
                killed: result.killed,
                point: shot.origin + direction * distance,
            });

            if result.killed {
                if let Some(enemy) = enemy {
                    // Ennemi : on signale l'élimination (statistiques, despawn, butin).
                    kills.write(EnemyKilled {
                        entity,
                        kind: enemy.kind,
                        position: transform.translation,
                        score: builtin_enemy_spec(enemy.kind).score,
                    });
                } else if let Some(dummy) = dummy.as_mut() {
                    dummy.dead = true;
                    dummy.respawn_timer = DUMMY_RESPAWN_SECS;
                    // La cible tombée s'aplatit au sol jusqu'à sa réapparition.
                    transform.scale = Vec3::new(1.0, 0.08, 1.0);
                }
            }
        }
    }
}

/// Résout les projectiles des ennemis tireurs : le décor bloque, puis la boîte
/// du joueur est testée.
fn resolve_enemy_shots(
    mut shots: MessageReader<EnemyShotFired>,
    arena: Res<CurrentArena>,
    mut players: Query<(&Player, &mut Vitals), (With<Player>, Without<Enemy>)>,
    mut damaged: MessageWriter<PlayerDamaged>,
) {
    let Ok((player, mut vitals)) = players.single_mut() else {
        let _ = shots.read().count();
        return;
    };
    let radius = player.move_config.radius;

    for shot in shots.read() {
        let wall_distance = arena
            .colliders
            .iter()
            .filter_map(|collider| collider.ray_hit(shot.origin, shot.direction, shot.range))
            .map(|hit| hit.distance)
            .fold(f32::INFINITY, f32::min);

        let feet = player.state.position;
        let bounds = Aabb::new(
            feet + Vec3::new(-radius, 0.0, -radius),
            feet + Vec3::new(radius, player.state.height, radius),
        );
        let Some(hit) = bounds.ray_hit(shot.origin, shot.direction, shot.range) else {
            continue;
        };
        if hit.distance >= wall_distance || hit.distance > shot.range {
            continue;
        }

        let result = vitals.apply_damage(shot.damage);
        if result.dealt > 0.0 {
            damaged.write(PlayerDamaged {
                amount: result.dealt,
            });
        }
    }
}

/// Dès que le joueur n'a plus de points de vie, passe la partie en fin de run.
fn check_player_death(
    players: Query<&Vitals, (With<Player>, Without<Enemy>)>,
    mut game_over: ResMut<GameOver>,
) {
    let Ok(vitals) = players.single() else {
        return;
    };
    if !vitals.is_alive() && !game_over.0 {
        game_over.0 = true;
        info!("Joueur éliminé — fin de la run.");
    }
}

/// Fait réapparaître les cibles d'entraînement touchées après leur délai.
fn tick_dummy_respawn(
    time: Res<Time>,
    mut dummies: Query<(&mut Transform, &mut TargetDummy, &mut Vitals)>,
) {
    for (mut transform, mut dummy, mut vitals) in &mut dummies {
        if !dummy.dead {
            continue;
        }
        dummy.respawn_timer -= time.delta_secs();
        if dummy.respawn_timer <= 0.0 {
            dummy.dead = false;
            dummy.respawn_timer = 0.0;
            vitals.reset();
            transform.scale = Vec3::ONE;
        }
    }
}
