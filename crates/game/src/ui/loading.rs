//! Écran de chargement : affiché pendant l'état `Loading` (résolution des
//! fichiers de données, puis des GLB en M2).

use bevy::prelude::*;

use crate::{app_state::AppState, ui::theme};

/// Astuces affichées sous le titre, une par entrée en jeu (rotation par temps).
const TIPS: [&str; 5] = [
    "Le couvert central (1,2 m) se saute : les caisses laterales (1,5 m) non.",
    "Le fusil a pompe place 8 plombs par tir : a bout portant, une cible tombe.",
    "Tirer a vide recharge automatiquement si la reserve n'est pas vide.",
    "Clic droit maintenu : precision accrue, champ de vision reduit.",
    "Les murs arretent les balles : servir d'un pilier pour se couvrir.",
];

/// Construit l'écran de chargement (détruit automatiquement en quittant `Loading`).
pub fn spawn_loading_screen(mut commands: Commands, time: Res<Time>) {
    let tip = TIPS[(time.elapsed_secs() as usize) % TIPS.len()];

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(18),
            ..default()
        },
        BackgroundColor(theme::BG_DARK),
        DespawnOnExit(AppState::Loading),
        Name::new("Écran de chargement"),
        children![
            (
                Text::new("CHARGEMENT..."),
                TextFont {
                    font_size: FontSize::Px(48.0),
                    ..default()
                },
                TextColor(theme::ACCENT),
            ),
            (
                Node {
                    width: px(360),
                    height: px(4),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)),
                children![(
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(theme::ACCENT),
                )],
            ),
            (
                Text::new(tip),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ),
        ],
    ));
}
