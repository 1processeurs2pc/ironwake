//! Interface : thème commun, menu principal, chargement, HUD, pause et fin de partie.

pub mod game_over;
pub mod hud;
pub mod loading;
pub mod main_menu;
pub mod pause;
pub mod theme;

use bevy::prelude::*;

use crate::app_state::AppState;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::MainMenu), main_menu::spawn_main_menu)
            .add_systems(OnEnter(AppState::Loading), loading::spawn_loading_screen)
            .add_systems(OnEnter(AppState::Playing), hud::spawn_hud)
            .add_systems(
                Update,
                (
                    hud::update_hud,
                    hud::update_crosshair.run_if(crate::app_state::gameplay_active),
                    hud::update_reload_hint,
                    hud::update_wave_hud,
                    hud::update_damage_flash,
                    hud::update_pickup_hint,
                    pause::sync_pause_overlay,
                    game_over::sync_game_over_overlay,
                    theme::style_buttons,
                ),
            );
    }
}
