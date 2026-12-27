//! Palette et composants d'interface partagés.

use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{ActivateOnPress, Button},
};

/// Fond très sombre du menu.
pub const BG_DARK: Color = Color::srgb(0.045, 0.050, 0.070);
/// Couleur d'accent (orange rétro).
pub const ACCENT: Color = Color::srgb(1.00, 0.55, 0.12);
/// Accent clair (survol, confirmations).
pub const ACCENT_HOVER: Color = Color::srgb(1.00, 0.72, 0.30);
/// Texte principal.
pub const TEXT: Color = Color::srgb(0.92, 0.94, 0.98);
/// Texte secondaire.
pub const TEXT_DIM: Color = Color::srgb(0.60, 0.64, 0.74);
/// Fond translucide des panneaux (pause).
pub const PANEL: Color = Color::srgba(0.02, 0.025, 0.04, 0.84);
/// Retour visuel de touche (impact, élimination).
pub const DANGER: Color = Color::srgb(1.00, 0.28, 0.24);

const BUTTON_NORMAL: Color = Color::srgb(0.11, 0.12, 0.17);
const BUTTON_HOVER: Color = Color::srgb(0.18, 0.20, 0.28);
const BUTTON_BORDER: Color = Color::srgb(0.28, 0.30, 0.40);

/// Bouton de menu standard : coque, libellé, états pressé/survol.
///
/// Retourne un bundle à compléter avec un observateur, par exemple :
/// `(menu_button("JOUER"), observe(on_play))`.
pub fn menu_button(label: &str) -> impl Bundle {
    (
        Button,
        ActivateOnPress,
        Hovered::default(),
        Node {
            width: px(320),
            height: px(56),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(BUTTON_NORMAL),
        BorderColor::all(BUTTON_BORDER),
        children![(
            Text::new(label.to_string()),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(TEXT),
        )],
    )
}

/// Applique la couleur de survol aux boutons dont l'état `Hovered` change.
pub fn style_buttons(
    mut buttons: Query<
        (&Hovered, &mut BackgroundColor, &mut BorderColor),
        (With<Button>, Changed<Hovered>),
    >,
) {
    for (hovered, mut background, mut border) in &mut buttons {
        if hovered.get() {
            background.0 = BUTTON_HOVER;
            border.set_all(ACCENT);
        } else {
            background.0 = BUTTON_NORMAL;
            border.set_all(BUTTON_BORDER);
        }
    }
}
