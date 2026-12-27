//! Ramassages du mode Survie : munitions et soins lâchés par les ennemis.
//!
//! - `spawn_drops_from_kills` lit `EnemyKilled`, tire le butin
//!   (`ironwake_core::pickups::roll_drop`) et pose un objet au sol (visuel
//!   blockout : cube coloré qui tourne).
//! - `tick_pickups` fait vieillir les objets, les fait tourner, teste la portée
//!   et applique l'effet (`try_collect`) sur la vie du joueur ou la réserve de
//!   l'arme équipée. Un objet expiré (25 s) ou ramassé est détruit.
//! - `PickupCollected` alimente le message court du HUD (« MUNITIONS +30 »).

use bevy::prelude::*;
use ironwake_core::{
    WeaponId,
    pickups::{CollectOutcome, CollectedGain, Pickup, PickupKind, roll_drop, try_collect},
    rng::Rng,
};

use crate::{
    app_state::{AppState, gameplay_active},
    assets::WeaponCatalogue,
    combat::Vitals,
    enemies::EnemyKilled,
    level::retro_material,
    player::Player,
    weapons::WeaponLoadout,
};

/// Graine du tirage de butin (même suite d'objets à chaque partie).
pub const PICKUP_SEED: u64 = 0x1_5EED_D20F;
/// Hauteur (m) du centre visuel des objets au-dessus du sol.
const PICKUP_HOVER_HEIGHT: f32 = 0.35;
/// Vitesse de rotation des objets au sol, en radians par seconde.
const PICKUP_SPIN_SPEED: f32 = 2.2;
/// Nombre maximal d'objets simultanés au sol : au-delà, les nouveaux butins
/// ne sont pas lâchés (les objets existants disparaissent seuls après 25 s).
const MAX_ACTIVE_PICKUPS: usize = 16;

/// Objet ramassable posé au sol (logique pure dans `ironwake_core::pickups::Pickup`).
#[derive(Component, Debug)]
pub struct WorldPickup(pub Pickup);

/// Générateur du butin des ennemis (remis à zéro à chaque chargement).
#[derive(Resource, Debug)]
pub struct PickupRng(Rng);

impl Default for PickupRng {
    fn default() -> Self {
        Self(Rng::new(PICKUP_SEED))
    }
}

/// Message émis quand le joueur ramasse un objet (HUD, statistiques).
#[derive(Message, Debug, Clone, Copy)]
pub struct PickupCollected {
    pub kind: PickupKind,
    pub gain: CollectedGain,
}

pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PickupRng>()
            .add_message::<PickupCollected>()
            .add_systems(OnEnter(AppState::Loading), reset_pickup_rng)
            .add_systems(Update, spawn_drops_from_kills)
            .add_systems(Update, tick_pickups.run_if(gameplay_active));
    }
}

fn reset_pickup_rng(mut rng: ResMut<PickupRng>) {
    rng.0 = Rng::new(PICKUP_SEED);
}

/// À chaque ennemi éliminé (mode Survie), tire le butin et pose l'objet à
/// l'endroit de sa mort. Un seul objet par ennemi au plus.
fn spawn_drops_from_kills(
    mut killed: MessageReader<EnemyKilled>,
    existing: Query<(), With<WorldPickup>>,
    mut rng: ResMut<PickupRng>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut active = existing.iter().count();
    for event in killed.read() {
        if active >= MAX_ACTIVE_PICKUPS {
            continue;
        }
        let Some(kind) = roll_drop(event.kind, &mut rng.0) else {
            continue;
        };
        spawn_pickup(
            &mut commands,
            &mut meshes,
            &mut materials,
            Pickup::new(kind, event.position),
        );
        active += 1;
    }
}

/// Crée le visuel blockout d'un ramassage : boîte jaune pour les munitions,
/// boîte verte pour les soins, légèrement au-dessus du sol et émissive.
fn spawn_pickup(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pickup: Pickup,
) {
    let (size, base, glow) = match pickup.kind() {
        PickupKind::Ammo { .. } => (
            Vec3::new(0.32, 0.20, 0.22),
            Color::srgb(0.95, 0.72, 0.16),
            LinearRgba::new(0.30, 0.18, 0.02, 1.0),
        ),
        PickupKind::Health { .. } => (
            Vec3::new(0.26, 0.26, 0.26),
            Color::srgb(0.24, 0.82, 0.38),
            LinearRgba::new(0.03, 0.20, 0.06, 1.0),
        ),
    };
    let position = pickup.position();

    commands.spawn((
        WorldPickup(pickup),
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(materials.add(StandardMaterial {
            emissive: glow,
            ..retro_material(base)
        })),
        Transform::from_translation(Vec3::new(
            position.x,
            position.y + PICKUP_HOVER_HEIGHT,
            position.z,
        )),
        Visibility::default(),
        DespawnOnExit(AppState::Playing),
        Name::new(format!("Ramassage {}", pickup.kind().label())),
    ));
}

/// Fait vieillir et tourner les objets au sol, puis tente le ramassage pour
/// le joueur : un objet expiré ou ramassé est détruit.
fn tick_pickups(
    time: Res<Time>,
    catalogue: Res<WeaponCatalogue>,
    mut commands: Commands,
    mut pickups: Query<(Entity, &mut WorldPickup, &mut Transform), Without<Player>>,
    mut players: Query<(&Player, &mut Vitals, &mut WeaponLoadout), With<Player>>,
    mut collected: MessageWriter<PickupCollected>,
) {
    let dt = time.delta_secs().min(0.1);
    let Ok((player, mut vitals, mut loadout)) = players.single_mut() else {
        return;
    };
    let player_feet = player.state.position;
    let index = loadout.arsenal.current_index();
    let weapon_id = WeaponId::ALL[index];
    let spec = catalogue.get(weapon_id);

    for (entity, mut pickup, mut transform) in &mut pickups {
        // Durée de vie écoulée : l'objet disparaît.
        if pickup.0.tick(dt) {
            commands.entity(entity).despawn();
            continue;
        }
        transform.rotation = Quat::from_rotation_y(PICKUP_SPIN_SPEED * dt) * transform.rotation;

        // Ramassage : la vie ou la réserve de l'arme équipée est modifiée
        // seulement si l'effet est utile (sinon l'objet reste au sol).
        let outcome = try_collect(
            &pickup.0,
            player_feet,
            &mut vitals.0,
            loadout.arsenal.current_mut(),
            spec,
        );
        if let CollectOutcome::Collected(gain) = outcome {
            commands.entity(entity).despawn();
            collected.write(PickupCollected {
                kind: pickup.0.kind(),
                gain,
            });
        }
    }
}
