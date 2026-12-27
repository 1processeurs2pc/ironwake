//! Mode Survie : directeur de vagues, apparitions d'ennemis et suivi de la vague.
//!
//! Le directeur (`ironwake_core::waves::WaveDirector`) décide *quoi* faire
//! apparaître et *quand* ; ce module choisit *où* (un emplacement dégagé de la
//! grille de navigation, à distance du joueur) et crée l'entité.

use bevy::prelude::*;
use ironwake_core::{
    EnemyKind,
    nav::NavGrid,
    waves::{WaveConfig, WaveDirector, WaveEvent},
};

use crate::{
    app_state::{AppState, GameMode, gameplay_active},
    combat::Vitals,
    enemies::{Enemy, EnemyAssets, NavGrids, spawn_enemy},
    player::Player,
    stats::RunStats,
};

/// Graine fixe du directeur de vagues (parties reproductibles).
pub const SURVIVAL_SEED: u64 = 0x1_50A1_CAFE;
/// Distance minimale (m) entre un point d'apparition et le joueur.
const MIN_SPAWN_DISTANCE: f32 = 7.0;
/// Emplacements d'apparition candidats `(x, z)`, au sol et loin des murs.
const SPAWN_POINTS: [(f32, f32); 7] = [
    (-12.0, -12.0),
    (12.0, -12.0),
    (0.0, -13.0),
    (-13.0, 0.0),
    (13.0, 0.0),
    (-12.0, 7.0),
    (12.0, 7.0),
];

/// Ressource du mode Survie : directeur de vagues et rotation des apparitions.
#[derive(Resource)]
pub struct Survival {
    pub director: WaveDirector,
    spawn_counter: usize,
}

pub struct SurvivalPlugin;

impl Plugin for SurvivalPlugin {
    fn build(&self, app: &mut App) {
        // La ressource est créée en Survie et retirée en Entraînement.
        app.add_systems(OnEnter(AppState::Playing), prepare_survival)
            .add_systems(Update, tick_waves.run_if(gameplay_active));
    }
}

/// Installe (ou retire) la ressource `Survival` selon le mode choisi.
fn prepare_survival(mode: Res<GameMode>, mut commands: Commands) {
    if *mode == GameMode::Survival {
        commands.insert_resource(Survival {
            director: WaveDirector::new(WaveConfig::default(), SURVIVAL_SEED),
            spawn_counter: 0,
        });
        info!("Mode Survie : préparation de la première vague.");
    } else {
        commands.remove_resource::<Survival>();
    }
}

/// Avance le directeur de vagues et traite ses événements.
#[allow(clippy::too_many_arguments)]
fn tick_waves(
    time: Res<Time>,
    survival: Option<ResMut<Survival>>,
    mut stats: ResMut<RunStats>,
    enemies: Query<&Vitals, With<Enemy>>,
    player: Query<&Player>,
    grids: Res<NavGrids>,
    assets: Option<Res<EnemyAssets>>,
    mut commands: Commands,
) {
    let Some(mut survival) = survival else {
        return;
    };
    let Some(assets) = assets else {
        return;
    };

    let dt = time.delta_secs().min(0.1);
    // Seuls les ennemis encore vivants comptent (un ennemi tué dans la frame
    // n'est détruit qu'à la frame suivante par `apply_enemy_kills`).
    let alive = enemies.iter().filter(|vitals| vitals.is_alive()).count();
    let events = survival.director.tick(dt, alive);
    let player_position = player
        .single()
        .map(|p| p.state.position)
        .unwrap_or(Vec3::ZERO);

    for event in events {
        match event {
            WaveEvent::WaveStarted { wave, budget } => {
                stats.wave_reached = stats.wave_reached.max(wave);
                info!("Vague {wave} : budget {budget} points.");
            }
            WaveEvent::SpawnRequested { kind, .. } => {
                let Some(position) =
                    choose_spawn_point(&mut *survival, kind, player_position, &grids)
                else {
                    warn!("Aucun point d'apparition libre pour {kind}.");
                    continue;
                };
                spawn_enemy(&mut commands, &assets, kind, position);
            }
            WaveEvent::WaveCleared { wave } => {
                info!("Vague {wave} nettoyée.");
            }
        }
    }
}

/// Choisit un emplacement d'apparition marchable pour l'archétype, de préférence
/// à au moins `MIN_SPAWN_DISTANCE` du joueur, en faisant tourner les candidats.
fn choose_spawn_point(
    survival: &mut Survival,
    kind: EnemyKind,
    player_position: Vec3,
    grids: &NavGrids,
) -> Option<Vec3> {
    let grid = grids.for_kind(kind);
    // Premier passage : un emplacement à au moins `MIN_SPAWN_DISTANCE` du joueur.
    if let Some(position) =
        pick_spawn_point(survival, grid, player_position, Some(MIN_SPAWN_DISTANCE))
    {
        return Some(position);
    }
    // Repli : n'importe quel emplacement marchable, même proche du joueur.
    pick_spawn_point(survival, grid, player_position, None)
}

/// Parcourt les emplacements candidats à partir du curseur de rotation et
/// retourne le premier emplacement marchable (et assez loin du joueur si
/// `min_distance` est fourni).
fn pick_spawn_point(
    survival: &mut Survival,
    grid: &NavGrid,
    player_position: Vec3,
    min_distance: Option<f32>,
) -> Option<Vec3> {
    let count = SPAWN_POINTS.len();
    for offset in 0..count {
        let index = (survival.spawn_counter + offset) % count;
        let (x, z) = SPAWN_POINTS[index];
        let candidate = Vec3::new(x, 0.0, z);
        let far_enough = min_distance.is_none_or(|min| {
            Vec2::new(
                candidate.x - player_position.x,
                candidate.z - player_position.z,
            )
            .length()
                >= min
        });
        if far_enough && grid.is_walkable_world(candidate) {
            survival.spawn_counter = (index + 1) % count;
            return Some(candidate);
        }
    }
    None
}
