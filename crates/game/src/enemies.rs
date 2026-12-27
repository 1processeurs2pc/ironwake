//! Ennemis du mode Survie, cibles d'entraînement et grilles de navigation.
//!
//! - Les **cibles d'entraînement** (mode `Training`) sont trois boîtes fixes au
//!   fond de l'arène qui encaissent les dégâts, tombent puis réapparaissent.
//! - Les **ennemis** (mode `Survival`) sont créés par `survival.rs` à partir
//!   du directeur de vagues. Leur cerveau (`ironwake_core::enemy::EnemyBrain`)
//!   décide de poursuivre ou d'attaquer ; ce module gère le chemin (A* sur la
//!   grille de navigation), le glissement contre le décor et les attaques.

use bevy::prelude::*;
use ironwake_core::{
    builtin_enemy_spec,
    enemy::{EnemyBrain, EnemyIntent, EnemyKind, EnemySpec, MELEE_REACH_MARGIN},
    health::Health as CoreHealth,
    level::{Arena, target_positions},
    nav::{NavGrid, slide_move},
};

use crate::{
    app_state::{AppState, training_mode},
    combat::{Hurtbox, PlayerDamaged, Vitals},
    level::{CurrentArena, retro_material},
    player::Player,
};

/// Demi-taille de la boîte d'une cible d'entraînement (0,8 × 1,8 × 0,8 m).
pub const DUMMY_HALF_EXTENTS: Vec3 = Vec3::new(0.4, 0.9, 0.4);
/// Points de vie d'une cible d'entraînement.
pub const DUMMY_HEALTH: f32 = 60.0;
/// Délai avant réapparition d'une cible, en secondes.
pub const DUMMY_RESPAWN_SECS: f32 = 2.5;

/// Intervalle entre deux calculs de chemin d'un même ennemi, en secondes.
const REPATH_INTERVAL_SECS: f32 = 0.35;
/// Distance (m) à laquelle un point de passage est considéré atteint.
const WAYPOINT_REACHED_RADIUS: f32 = 0.3;
/// Distance (m) de déplacement d'un changement de destination avant de recalculer.
const GOAL_SHIFT_RADIUS: f32 = 1.0;
/// Portée maximale d'un projectile ennemi, en mètres.
const ENEMY_SHOT_RANGE_M: f32 = 80.0;

/// Message émis quand un ennemi est éliminé par un tir du joueur.
///
/// Lu par `apply_enemy_kills` (destruction de l'entité), `stats.rs`
/// (éliminations, score) et `pickups.rs` (tirage du butin à la position de
/// la mort).
#[derive(Message, Debug, Clone, Copy)]
pub struct EnemyKilled {
    pub entity: Entity,
    pub kind: EnemyKind,
    /// Position des pieds de l'ennemi au moment de son élimination.
    pub position: Vec3,
    /// Points de score accordés.
    pub score: u32,
}

/// Marqueur et état d'une cible d'entraînement.
#[derive(Component, Debug)]
pub struct TargetDummy {
    pub half_extents: Vec3,
    pub dead: bool,
    pub respawn_timer: f32,
}

impl TargetDummy {
    pub fn new(half_extents: Vec3) -> Self {
        Self {
            half_extents,
            dead: false,
            respawn_timer: 0.0,
        }
    }
}

/// Ennemi du mode Survie. La translation de l'entité est celle des **pieds** ;
/// le visuel est un enfant centré sur la boîte (`y = hauteur / 2`).
#[derive(Component, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub brain: EnemyBrain,
    /// Points de passage courants (centres de cellules, lissés).
    pub path: Vec<Vec3>,
    pub path_index: usize,
    /// Temps restant avant le prochain calcul de chemin, en secondes.
    pub repath_timer: f32,
    /// Dernière destination planifiée.
    pub last_goal: Vec3,
    /// Orientation appliquée au visuel, en radians.
    pub facing_yaw: f32,
}

impl Enemy {
    pub fn new(kind: EnemyKind) -> Self {
        Self {
            kind,
            brain: EnemyBrain::new(),
            path: Vec::new(),
            path_index: 0,
            repath_timer: 0.0,
            last_goal: Vec3::ZERO,
            facing_yaw: 0.0,
        }
    }
}

/// Grilles de navigation et caractéristiques des archétypes.
///
/// Les grilles sont construites une fois au démarrage (rayon et hauteur propres
/// à chaque archétype) ; les caractéristiques conservées ici évitent de
/// reconstruire un `EnemySpec` à chaque image et pour chaque ennemi.
#[derive(Resource)]
pub struct NavGrids {
    grids: [NavGrid; 3],
    specs: [EnemySpec; 3],
}

impl NavGrids {
    /// Construit les trois grilles à partir de l'arène (mêmes blocs que la collision).
    pub fn new(arena: &Arena) -> Self {
        let specs = EnemyKind::ALL.map(builtin_enemy_spec);
        let grids = EnemyKind::ALL.map(|kind| {
            let spec = &specs[kind_index(kind)];
            NavGrid::from_arena(arena, spec.radius, spec.height)
        });
        Self { grids, specs }
    }

    /// Grille de l'archétype demandé.
    pub fn for_kind(&self, kind: EnemyKind) -> &NavGrid {
        &self.grids[kind_index(kind)]
    }

    /// Caractéristiques de l'archétype demandé (sans allocation).
    pub fn spec(&self, kind: EnemyKind) -> &EnemySpec {
        &self.specs[kind_index(kind)]
    }
}

/// Maillages et matériaux partagés des ennemis (créés une fois par partie).
#[derive(Resource)]
pub struct EnemyAssets {
    meshes: [Handle<Mesh>; 3],
    materials: [Handle<StandardMaterial>; 3],
}

impl EnemyAssets {
    pub fn mesh(&self, kind: EnemyKind) -> Handle<Mesh> {
        self.meshes[kind_index(kind)].clone()
    }

    pub fn material(&self, kind: EnemyKind) -> Handle<StandardMaterial> {
        self.materials[kind_index(kind)].clone()
    }
}

/// Indice de tableau d'un archétype (ordre de `EnemyKind::ALL`).
fn kind_index(kind: EnemyKind) -> usize {
    match kind {
        EnemyKind::Stalker => 0,
        EnemyKind::Shooter => 1,
        EnemyKind::Brute => 2,
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<EnemyKilled>()
            .add_systems(Startup, build_nav_grids)
            .add_systems(
                OnEnter(AppState::Playing),
                (
                    prepare_enemy_assets,
                    spawn_training_dummies.run_if(training_mode),
                ),
            )
            .add_systems(Update, apply_enemy_kills)
            .add_systems(
                Update,
                tick_enemies.run_if(crate::app_state::gameplay_active),
            );
    }
}

fn build_nav_grids(mut commands: Commands, current: Res<CurrentArena>) {
    commands.insert_resource(NavGrids::new(&current.arena));
}

/// Crée les maillages et matériaux des trois archétypes (une fois par entrée en jeu).
fn prepare_enemy_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let meshes_out: [Handle<Mesh>; 3] = EnemyKind::ALL.map(|kind| {
        let spec = builtin_enemy_spec(kind);
        meshes.add(Cuboid::new(
            spec.radius * 2.0,
            spec.height,
            spec.radius * 2.0,
        ))
    });
    let materials_out: [Handle<StandardMaterial>; 3] = EnemyKind::ALL.map(|kind| {
        let (base, glow) = match kind {
            EnemyKind::Stalker => (
                Color::srgb(0.86, 0.22, 0.16),
                LinearRgba::new(0.24, 0.03, 0.02, 1.0),
            ),
            EnemyKind::Shooter => (
                Color::srgb(0.88, 0.70, 0.16),
                LinearRgba::new(0.20, 0.14, 0.02, 1.0),
            ),
            EnemyKind::Brute => (
                Color::srgb(0.34, 0.46, 0.80),
                LinearRgba::new(0.04, 0.07, 0.16, 1.0),
            ),
        };
        materials.add(StandardMaterial {
            emissive: glow,
            ..retro_material(base)
        })
    });
    commands.insert_resource(EnemyAssets {
        meshes: meshes_out,
        materials: materials_out,
    });
}

/// Fait apparaître un ennemi à la position donnée (pieds au sol).
pub fn spawn_enemy(commands: &mut Commands, assets: &EnemyAssets, kind: EnemyKind, position: Vec3) {
    let spec = builtin_enemy_spec(kind);
    let half = spec.half_extents();

    let root = commands
        .spawn((
            Enemy::new(kind),
            Vitals(CoreHealth::new(spec.max_health)),
            Hurtbox {
                half_extents: half,
                center: Vec3::Y * half.y,
            },
            Transform::from_translation(position),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
            Name::new(format!("Ennemi {}", spec.name)),
        ))
        .id();

    commands.spawn((
        Mesh3d(assets.mesh(kind)),
        MeshMaterial3d(assets.material(kind)),
        Transform::from_xyz(0.0, half.y, 0.0),
        ChildOf(root),
        Name::new(format!("Visuel {}", spec.name)),
    ));
}

/// Supprime les entités des ennemis éliminés (le message porte aussi le score).
fn apply_enemy_kills(mut killed: MessageReader<EnemyKilled>, mut commands: Commands) {
    for event in killed.read() {
        commands.entity(event.entity).despawn();
    }
}

/// Avance tous les ennemis vivants : perception, cerveau, chemin, déplacement et attaques.
#[allow(clippy::too_many_arguments)]
fn tick_enemies(
    time: Res<Time>,
    arena: Res<CurrentArena>,
    grids: Res<NavGrids>,
    mut players: Query<(&Player, &mut Vitals), (With<Player>, Without<Enemy>)>,
    mut enemies: Query<(&mut Enemy, &mut Transform, &mut Vitals), Without<Player>>,
    mut shots: MessageWriter<crate::combat::EnemyShotFired>,
    mut damaged: MessageWriter<PlayerDamaged>,
) {
    let dt = time.delta_secs().min(0.1);
    if dt <= 0.0 {
        return;
    }
    let Ok((player, mut player_vitals)) = players.single_mut() else {
        return;
    };
    let player_feet = player.state.position;
    let player_eye =
        player_feet + Vec3::Y * (player.state.height - player.move_config.eye_below_top);

    for (mut enemy, mut transform, mut vitals) in &mut enemies {
        if !vitals.is_alive() {
            continue;
        }
        let spec = grids.spec(enemy.kind);
        let position = transform.translation;
        let enemy_eye = position + Vec3::Y * (spec.height * 0.8);

        // Ligne de vue : aucun collider entre les yeux de l'ennemi et ceux du joueur.
        let to_player_eye = player_eye - enemy_eye;
        let eye_distance = to_player_eye.length();
        let has_line_of_sight = if eye_distance <= 1e-3 {
            true
        } else {
            let direction = to_player_eye / eye_distance;
            let wall_distance = arena
                .colliders
                .iter()
                .filter_map(|collider| collider.ray_hit(enemy_eye, direction, eye_distance))
                .map(|hit| hit.distance)
                .fold(f32::INFINITY, f32::min);
            wall_distance >= eye_distance - 0.05
        };

        let intents = enemy
            .brain
            .tick(dt, spec, position, player_feet, has_line_of_sight);

        for intent in intents {
            match intent {
                EnemyIntent::Move(direct) => {
                    let grid = grids.for_kind(enemy.kind);
                    let goal = enemy.brain.last_known_target().unwrap_or(player_feet);
                    enemy.repath_timer -= dt;
                    let goal_shift =
                        Vec2::new(goal.x - enemy.last_goal.x, goal.z - enemy.last_goal.z).length();
                    if enemy.repath_timer <= 0.0
                        || enemy.path.is_empty()
                        || goal_shift > GOAL_SHIFT_RADIUS
                    {
                        match grid.find_path(position, goal) {
                            Some(path) => enemy.path = path,
                            None => enemy.path.clear(),
                        }
                        enemy.path_index = 0;
                        enemy.repath_timer = REPATH_INTERVAL_SECS;
                        enemy.last_goal = goal;
                    }

                    // Cap : prochain point de passage, ou direction directe du cerveau.
                    let mut steer = horizontal_unit(direct);
                    while enemy.path_index < enemy.path.len() {
                        let waypoint = enemy.path[enemy.path_index];
                        let to_waypoint =
                            Vec3::new(waypoint.x - position.x, 0.0, waypoint.z - position.z);
                        let distance = to_waypoint.length();
                        if distance < WAYPOINT_REACHED_RADIUS {
                            enemy.path_index += 1;
                            continue;
                        }
                        steer = Some(to_waypoint / distance);
                        break;
                    }

                    if let Some(direction) = steer {
                        let delta = direction * spec.move_speed * dt;
                        let moved =
                            slide_move(position, delta, spec.half_extents(), &arena.colliders);
                        transform.translation = moved;
                        enemy.facing_yaw = (-direction.x).atan2(-direction.z);
                        transform.rotation = Quat::from_rotation_y(enemy.facing_yaw);
                    }
                }
                EnemyIntent::Attack => {
                    if spec.ranged {
                        // Tir vers le torse du joueur (hitscan résolu par combat.rs).
                        let chest = player_feet + Vec3::Y * (player.state.height * 0.65);
                        let direction = (chest - enemy_eye).normalize_or_zero();
                        if direction != Vec3::ZERO {
                            shots.write(crate::combat::EnemyShotFired {
                                origin: enemy_eye,
                                direction,
                                damage: spec.damage,
                                range: ENEMY_SHOT_RANGE_M,
                            });
                        }
                    } else {
                        // Coup de mêlée : touche si la cible est restée à portée.
                        let to_target = player_feet - position;
                        let distance = Vec2::new(to_target.x, to_target.z).length();
                        if distance <= spec.attack_range + MELEE_REACH_MARGIN {
                            let result = player_vitals.apply_damage(spec.damage);
                            if result.dealt > 0.0 {
                                damaged.write(PlayerDamaged {
                                    amount: result.dealt,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Direction horizontale normée d'un vecteur, si elle n'est pas nulle.
fn horizontal_unit(vector: Vec3) -> Option<Vec3> {
    let horizontal = Vec3::new(vector.x, 0.0, vector.z);
    let length = horizontal.length();
    if length > 1e-4 {
        Some(horizontal / length)
    } else {
        None
    }
}

/// Les trois cibles d'entraînement (mode `Training` uniquement).
fn spawn_training_dummies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(
        DUMMY_HALF_EXTENTS.x * 2.0,
        DUMMY_HALF_EXTENTS.y * 2.0,
        DUMMY_HALF_EXTENTS.z * 2.0,
    ));
    let material = materials.add(StandardMaterial {
        emissive: LinearRgba::new(0.55, 0.18, 0.02, 1.0),
        ..retro_material(Color::srgb(0.95, 0.45, 0.10))
    });

    for position in target_positions() {
        commands.spawn((
            TargetDummy::new(DUMMY_HALF_EXTENTS),
            Hurtbox {
                half_extents: DUMMY_HALF_EXTENTS,
                center: Vec3::ZERO,
            },
            Vitals(CoreHealth::new(DUMMY_HEALTH)),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            // La translation de l'entité est le centre de la boîte.
            Transform::from_translation(position + Vec3::Y * DUMMY_HALF_EXTENTS.y),
            DespawnOnExit(AppState::Playing),
            Name::new("Cible d'entraînement"),
        ));
    }
}
