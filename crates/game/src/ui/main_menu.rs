//! Menu principal : titre, choix du mode (Survie / Entraînement) et Quitter.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    app_state::{AppState, GameMode},
    ui::theme,
};

pub fn spawn_main_menu(mut commands: Commands) {
    // Caméra 2D dédiée à l'interface (aucune caméra 3D n'existe dans cet état).
    commands.spawn((
        Camera2d,
        DespawnOnExit(AppState::MainMenu),
        Name::new("Caméra menu"),
    ));

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(14),
            ..default()
        },
        BackgroundColor(theme::BG_DARK),
        DespawnOnExit(AppState::MainMenu),
        Name::new("Menu principal"),
        children![
            (
                Text::new("IRONWAKE"),
                TextFont {
                    font_size: FontSize::Px(92.0),
                    ..default()
                },
                TextColor(theme::ACCENT),
            ),
            (
                Text::new("FPS retro - prototype Bevy 0.20"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
            (
                Node {
                    height: px(26),
                    ..default()
                },
            ),
            (theme::menu_button("SURVIE"), observe(start_survival)),
            (theme::menu_button("ENTRAINEMENT"), observe(start_training)),
            (theme::menu_button("QUITTER"), observe(quit_game)),
            (
                Node {
                    height: px(18),
                    ..default()
                },
            ),
            (
                Text::new("ZQSD : bouger  |  Souris : viser  |  Clic gauche : tirer  |  Clic droit : viser (ADS)  |  R : recharger  |  1-4 : armes  |  Echap : pause"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
        ],
    ));
}

fn start_survival(
    _: On<Activate>,
    mut mode: ResMut<GameMode>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    *mode = GameMode::Survival;
    next_state.set(AppState::Loading);
}

fn start_training(
    _: On<Activate>,
    mut mode: ResMut<GameMode>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    *mode = GameMode::Training;
    next_state.set(AppState::Loading);
}

fn quit_game(_: On<Activate>, mut commands: Commands) {
    commands.write_message(AppExit::Success);
}
