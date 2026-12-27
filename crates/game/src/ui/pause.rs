//! Écran de pause : superposé au jeu gelé, sans détruire le monde.

use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

use crate::{
    app_state::{AppState, Paused},
    ui::theme,
};

#[derive(Component)]
struct PauseOverlay;

/// Affiche ou retire l'écran de pause selon l'état de la ressource `Paused`.
pub fn sync_pause_overlay(
    paused: Res<Paused>,
    overlays: Query<Entity, With<PauseOverlay>>,
    mut commands: Commands,
) {
    if !paused.is_changed() {
        return;
    }

    if paused.0 {
        if !overlays.is_empty() {
            return;
        }
        commands.spawn(pause_overlay());
    } else {
        for entity in &overlays {
            commands.entity(entity).despawn();
        }
    }
}

fn pause_overlay() -> impl Bundle {
    (
        PauseOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(14),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        GlobalZIndex(50),
        Name::new("Écran de pause"),
        children![
            (
                Text::new("PAUSE"),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(theme::ACCENT),
            ),
            (theme::menu_button("REPRENDRE"), observe(resume_game)),
            (
                theme::menu_button("RETOUR AU MENU"),
                observe(return_to_menu)
            ),
            (
                Text::new("Echap : reprendre"),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
        ],
    )
}

fn resume_game(_: On<Activate>, mut paused: ResMut<Paused>) {
    paused.0 = false;
}

fn return_to_menu(_: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::MainMenu);
}
