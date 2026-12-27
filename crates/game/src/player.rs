//! Joueur : création, déplacement (pas fixe) et synchronisation du transform.

use bevy::prelude::*;
use ironwake_core::{
    health::Health as CoreHealth,
    movement::{self, MoveConfig, MoveInput, MoveState},
};

use crate::{
    app_state::{AppState, gameplay_active},
    assets::WeaponCatalogue,
    camera::PlayerCamera,
    combat::Vitals,
    input::PlayerIntent,
    level::CurrentArena,
    settings::UserSettings,
    weapons::WeaponLoadout,
};

/// Vie initiale du joueur.
pub const PLAYER_MAX_HEALTH: f32 = 100.0;

/// Composant du joueur : état de déplacement et orientation de visée.
#[derive(Component, Debug)]
pub struct Player {
    pub state: MoveState,
    /// Lacet en radians (0 = regarde vers -Z).
    pub yaw: f32,
    /// Tangage en radians (positif = regarde vers le haut).
    pub pitch: f32,
    /// Recul temporaire ajouté au tangage, en radians.
    pub recoil_pitch: f32,
    /// Constantes de déplacement (sans le multiplicateur de l'arme équipée).
    pub move_config: MoveConfig,
}

/// Multiplicateur de vitesse imposé par l'arme équipée (1.0 = aucune arme).
#[derive(Component, Debug, Clone, Copy)]
pub struct MoveSpeedScale(pub f32);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_player)
            .add_systems(FixedUpdate, move_player.run_if(gameplay_active))
            .add_systems(Update, sync_player_rotation.run_if(gameplay_active));
    }
}

/// Crée le joueur et sa caméra au point d'apparition de l'arène.
pub fn spawn_player(
    mut commands: Commands,
    arena: Res<CurrentArena>,
    catalogue: Res<WeaponCatalogue>,
    settings: Res<UserSettings>,
) {
    let config = MoveConfig::default();
    let spawn = arena.arena.spawn;
    let yaw = arena.arena.spawn_yaw;
    let eye_height = config.stand_height - config.eye_below_top;

    let player_entity = commands
        .spawn((
            Player {
                state: MoveState::new(spawn, &config),
                yaw,
                pitch: 0.0,
                recoil_pitch: 0.0,
                move_config: config,
            },
            Vitals(CoreHealth::new(PLAYER_MAX_HEALTH)),
            WeaponLoadout::new(&catalogue.ordered_specs()),
            MoveSpeedScale(1.0),
            Transform::from_translation(spawn).with_rotation(Quat::from_rotation_y(yaw)),
            DespawnOnExit(AppState::Playing),
            Name::new("Joueur"),
        ))
        .id();

    commands.spawn((
        PlayerCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: settings.fov_deg.to_radians(),
            near: 0.05,
            far: 250.0,
            ..default()
        }),
        Transform::from_xyz(0.0, eye_height, 0.0),
        // La caméra est la racine de la vue d'arme (enfant) : la visibilité
        // explicite garantit la propagation aux enfants de la caméra.
        Visibility::default(),
        ChildOf(player_entity),
        DespawnOnExit(AppState::Playing),
        Name::new("Caméra joueur"),
    ));
}

/// Pas fixe (64 Hz) : applique l'intention au contrôleur cinématique du noyau.
fn move_player(
    time: Res<Time<Fixed>>,
    intent: Res<PlayerIntent>,
    arena: Res<CurrentArena>,
    mut players: Query<(&mut Player, &mut Transform, &MoveSpeedScale)>,
) {
    let dt = time.delta_secs();
    for (mut player, mut transform, scale) in &mut players {
        let factor = scale.0.clamp(0.1, 2.0);
        let mut config = player.move_config;
        config.walk_speed *= factor;
        config.sprint_speed *= factor;
        config.crouch_speed *= factor;

        let input = MoveInput {
            forward: intent.move_forward,
            right: intent.move_right,
            jump: intent.jump,
            crouch: intent.crouch,
            sprint: intent.sprint,
            yaw: player.yaw,
        };

        movement::step(&mut player.state, &input, &config, &arena.colliders, dt);
        transform.translation = player.state.position;
    }
}

/// Le lacet du joueur pilote la rotation de son entité (la caméra enfant gère le tangage).
fn sync_player_rotation(mut players: Query<(&Player, &mut Transform)>) {
    for (player, mut transform) in &mut players {
        transform.rotation = Quat::from_rotation_y(player.yaw);
    }
}
