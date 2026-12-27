//! Caméra première personne : visée souris, recul, visée (ADS) et champ de vision.

use bevy::prelude::*;

use crate::{
    app_state::gameplay_active, input::PlayerIntent, player::Player, settings::UserSettings,
};

/// Limite de tangage (vers le haut ou le bas), en degrés.
pub const MAX_PITCH_DEG: f32 = 89.0;
/// Vitesse de retour du recul (décroissance exponentielle par seconde).
const RECOIL_RECOVERY_PER_SEC: f32 = 7.0;
/// Facteur appliqué au FOV en visée (ADS) : 75° → 60°.
pub const AIM_FOV_SCALE: f32 = 0.8;
/// Vitesse d'interpolation du FOV (décroissance exponentielle par seconde).
const FOV_LERP_PER_SEC: f32 = 14.0;

/// Marqueur de la caméra du joueur (créée par `player.rs`).
#[derive(Component)]
pub struct PlayerCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (apply_look, sync_camera_eye_height, apply_fov).run_if(gameplay_active),
        );
    }
}

/// Applique la visée souris : lacet au joueur, tangage + recul à la caméra.
fn apply_look(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    mut player: Single<&mut Player>,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    let max_pitch = MAX_PITCH_DEG.to_radians();

    player.yaw -= intent.look_degrees.x.to_radians();
    player.pitch = (player.pitch - intent.look_degrees.y.to_radians()).clamp(-max_pitch, max_pitch);

    // Le recul ajouté par les armes redescend progressivement.
    let decay = (-RECOIL_RECOVERY_PER_SEC * time.delta_secs()).exp();
    player.recoil_pitch *= decay;
    if player.recoil_pitch.abs() < 1e-4 {
        player.recoil_pitch = 0.0;
    }

    let total_pitch =
        (player.pitch + player.recoil_pitch).clamp(-max_pitch * 1.15, max_pitch * 1.15);
    camera.rotation = Quat::from_rotation_x(total_pitch);
}

/// Place la caméra à hauteur des yeux selon la posture (debout / accroupi).
fn sync_camera_eye_height(
    player: Single<&Player>,
    mut camera: Single<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    camera.translation = Vec3::new(
        0.0,
        player.state.height - player.move_config.eye_below_top,
        0.0,
    );
}

/// Fait glisser le champ de vision vers sa cible : `fov_deg` au repos,
/// `fov_deg × AIM_FOV_SCALE` en visée (transition d'environ 0,1 s).
fn apply_fov(
    time: Res<Time>,
    settings: Res<UserSettings>,
    intent: Res<PlayerIntent>,
    mut projection: Single<&mut Projection, With<PlayerCamera>>,
) {
    if let Projection::Perspective(perspective) = &mut **projection {
        let target =
            settings.fov_deg.to_radians() * if intent.aiming { AIM_FOV_SCALE } else { 1.0 };
        let blend = 1.0 - (-FOV_LERP_PER_SEC * time.delta_secs()).exp();
        perspective.fov += (target - perspective.fov) * blend;
    }
}
