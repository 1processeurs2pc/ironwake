//! Écran de fin de run (mode Survie) : « ÉLIMINÉ », statistiques, REJOUER / MENU.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    app_state::{AppState, GameOver},
    stats::RunStats,
    ui::theme,
};

#[derive(Component)]
struct GameOverOverlay;

/// Affiche ou retire l'écran de fin de partie selon la ressource `GameOver`.
pub fn sync_game_over_overlay(
    game_over: Res<GameOver>,
    stats: Res<RunStats>,
    overlays: Query<Entity, With<GameOverOverlay>>,
    mut commands: Commands,
) {
    if !game_over.is_changed() {
        return;
    }

    if game_over.0 {
        if !overlays.is_empty() {
            return;
        }
        commands.spawn(game_over_overlay(&stats));
    } else {
        for entity in &overlays {
            commands.entity(entity).despawn();
        }
    }
}

/// Ligne « libellé … valeur » de l'écran de résultats.
fn stat_line(label: &str, value: String) -> impl Bundle {
    (
        Node {
            width: px(380),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        children![
            (
                Text::new(label.to_string()),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
            (
                Text::new(value),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(theme::TEXT),
            ),
        ],
    )
}

fn game_over_overlay(stats: &RunStats) -> impl Bundle {
    (
        GameOverOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        GlobalZIndex(60),
        DespawnOnExit(AppState::Playing),
        Name::new("Écran de fin de partie"),
        children![
            (
                Text::new("ELIMINE"),
                TextFont {
                    font_size: FontSize::Px(72.0),
                    ..default()
                },
                TextColor(theme::DANGER),
            ),
            (
                Text::new("La vague ne vous a pas laisse de seconde chance."),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
            (Node {
                height: px(8),
                ..default()
            },),
            stat_line("VAGUE ATTEINTE", stats.wave_reached.to_string()),
            stat_line("ELIMINATIONS", stats.kills.to_string()),
            stat_line("SCORE", stats.score.to_string()),
            stat_line("TEMPS", stats.formatted_time()),
            stat_line("PRECISION", format!("{} %", stats.accuracy_percent())),
            (Node {
                height: px(14),
                ..default()
            },),
            (theme::menu_button("REJOUER"), observe(replay)),
            (theme::menu_button("MENU"), observe(back_to_menu)),
        ],
    )
}

fn replay(_: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::Loading);
}

fn back_to_menu(_: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::MainMenu);
}
