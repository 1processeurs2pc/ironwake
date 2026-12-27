//! Effets visuels légers : éclair de bouche lors des tirs.
//!
//! Une lumière ponctuelle enfant de la caméra s'allume brièvement à chaque
//! `ShotsFired`. Les flashs de texture, traçantes, impacts et particules
//! arrivent en M4 (voir `docs/03-plan-developpement.md`).

use bevy::prelude::*;

use crate::{
    app_state::{AppState, gameplay_active},
    camera::PlayerCamera,
    combat::ShotsFired,
};

/// Intensité maximale de l'éclair (lumens).
const MUZZLE_PEAK_LUMENS: f32 = 350_000.0;
/// Durée de l'éclair, en secondes.
const MUZZLE_FLASH_SECS: f32 = 0.055;
/// Position de l'éclair devant la caméra (espace caméra).
const MUZZLE_OFFSET: Vec3 = Vec3::new(0.22, -0.10, -0.75);

/// Énergie restante de l'éclair, dans `[0.0, 1.0]`.
#[derive(Component, Default)]
struct MuzzleFlash {
    energy: f32,
}

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        // La caméra du joueur est créée par `player::spawn_player` dans le même
        // schedule : on attend qu'elle existe avant de lui attacher la lumière.
        app.add_systems(
            OnEnter(AppState::Playing),
            spawn_muzzle_light.after(crate::player::spawn_player),
        )
        .add_systems(
            Update,
            (trigger_muzzle_flash, decay_muzzle_flash)
                .chain()
                .run_if(gameplay_active),
        );
    }
}

fn spawn_muzzle_light(mut commands: Commands, camera: Single<Entity, With<PlayerCamera>>) {
    commands.spawn((
        MuzzleFlash::default(),
        PointLight {
            color: Color::srgb(1.0, 0.74, 0.36),
            intensity: 0.0,
            range: 14.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(MUZZLE_OFFSET),
        Visibility::default(),
        ChildOf(*camera),
        DespawnOnExit(AppState::Playing),
        Name::new("Éclair de bouche"),
    ));
}

fn trigger_muzzle_flash(
    mut shots: MessageReader<ShotsFired>,
    mut flashes: Query<&mut MuzzleFlash>,
) {
    for _shot in shots.read() {
        for mut flash in &mut flashes {
            flash.energy = 1.0;
        }
    }
}

fn decay_muzzle_flash(time: Res<Time>, mut flashes: Query<(&mut MuzzleFlash, &mut PointLight)>) {
    let dt = time.delta_secs();
    for (mut flash, mut light) in &mut flashes {
        if flash.energy <= 0.0 {
            continue;
        }
        flash.energy = (flash.energy - dt / MUZZLE_FLASH_SECS).max(0.0);
        light.intensity = flash.energy * MUZZLE_PEAK_LUMENS;
    }
}
