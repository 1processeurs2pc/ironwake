//! Application Bevy d'IRONWAKE.
//!
//! `IronwakePlugin` est le point d'assemblage : il enregistre les états, les
//! ressources globales et les plugins de chaque module de gameplay. Chaque
//! module vit dans son propre fichier et possède son plugin, ce qui permet de
//! le désactiver ou de le remplacer sans toucher aux autres.

pub mod app_state;
pub mod assets;
pub mod audio;
pub mod camera;
pub mod combat;
pub mod enemies;
pub mod fx;
pub mod input;
pub mod level;
pub mod pickups;
pub mod player;
pub mod save;
pub mod settings;
pub mod stats;
pub mod survival;
pub mod ui;
pub mod weapons;

use bevy::prelude::*;

use app_state::{AppState, GameMode, GameOver, Paused};
use settings::UserSettings;

/// Plugin racine du jeu : assemble tous les plugins de gameplay.
pub struct IronwakePlugin;

impl Plugin for IronwakePlugin {
    fn build(&self, app: &mut App) {
        info!("IRONWAKE {} — démarrage", env!("CARGO_PKG_VERSION"));

        app.init_state::<AppState>()
            .init_resource::<Paused>()
            .init_resource::<GameOver>()
            .init_resource::<GameMode>()
            .init_resource::<UserSettings>()
            .add_plugins((
                assets::GameAssetsPlugin,
                input::InputPlugin,
                camera::CameraPlugin,
                level::LevelPlugin,
                player::PlayerPlugin,
                weapons::WeaponPlugin,
                combat::CombatPlugin,
                enemies::EnemyPlugin,
                fx::FxPlugin,
                ui::UiPlugin,
                audio::AudioPlugin,
                save::SavePlugin,
            ))
            .add_plugins((
                stats::StatsPlugin,
                survival::SurvivalPlugin,
                pickups::PickupPlugin,
            ))
            .add_systems(OnEnter(AppState::MainMenu), reset_run_flags)
            .add_systems(OnEnter(AppState::Loading), reset_run_flags)
            .add_systems(OnEnter(AppState::Playing), log_gameplay_start)
            .add_systems(OnEnter(AppState::Loading), log_loading_start);
    }
}

/// Revenir au menu ou relancer une partie (passage par `Loading`) repart
/// toujours d'un état de jeu propre : ni pause, ni fin de partie.
fn reset_run_flags(mut paused: ResMut<Paused>, mut game_over: ResMut<GameOver>) {
    paused.0 = false;
    game_over.0 = false;
}

fn log_loading_start() {
    info!("Chargement des données de jeu...");
}

fn log_gameplay_start() {
    info!("Entrée en jeu — Échap pour mettre en pause.");
}
