//! Arène blockout : rendu des blocs du noyau, lumières et colliders partagés.

use bevy::prelude::*;
use ironwake_core::{
    collision::Aabb,
    level::{Arena, BlockKind, blockout_arena},
};

use crate::app_state::AppState;

/// Arène courante et ses colliders (calculés une fois).
#[derive(Resource)]
pub struct CurrentArena {
    pub arena: Arena,
    pub colliders: Vec<Aabb>,
}

impl CurrentArena {
    pub fn new(arena: Arena) -> Self {
        let colliders = arena.colliders();
        Self { arena, colliders }
    }
}

/// Matériau rétro : rugosité 1.0 et spéculaire 0.0, comme recommandé par
/// l'auteur du Retro Weapons Pack pour obtenir un rendu net et mat.
pub fn retro_material(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    }
}

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CurrentArena::new(blockout_arena()))
            .add_systems(OnEnter(AppState::Playing), spawn_arena);
    }
}

fn spawn_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    current: Res<CurrentArena>,
) {
    // Lumière directionnelle (soleil froid) avec ombres.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.82, 0.88, 1.0),
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 16.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(AppState::Playing),
        Name::new("Soleil"),
    ));

    // Lumière d'appoint chaude au-dessus de l'arène (sans ombres).
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.45),
            intensity: 6_000_000.0,
            range: 40.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 7.5, -2.0),
        DespawnOnExit(AppState::Playing),
        Name::new("Lumière d'appoint"),
    ));

    // Ambiance bleutée pour déboucher les ombres.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.55, 0.62, 0.85),
        brightness: 220.0,
        ..default()
    });

    // Un seul maillage cube unité, mis à l'échelle pour chaque bloc.
    let unit_cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    let floor_material = materials.add(retro_material(Color::srgb(0.10, 0.11, 0.14)));
    let wall_material = materials.add(retro_material(Color::srgb(0.15, 0.17, 0.24)));
    let pillar_material = materials.add(StandardMaterial {
        emissive: LinearRgba::new(0.0, 0.05, 0.06, 1.0),
        ..retro_material(Color::srgb(0.08, 0.30, 0.34))
    });
    let crate_material = materials.add(retro_material(Color::srgb(0.62, 0.34, 0.12)));

    for block in &current.arena.blocks {
        let material = match block.kind {
            BlockKind::Floor => &floor_material,
            BlockKind::Wall => &wall_material,
            BlockKind::Pillar => &pillar_material,
            BlockKind::Crate => &crate_material,
        };
        commands.spawn((
            Mesh3d(unit_cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(block.center).with_scale(block.half_extents * 2.0),
            DespawnOnExit(AppState::Playing),
            Name::new("Bloc blockout"),
        ));
    }
}
