//! HUD en jeu : viseur, vie, arme, munitions, vague, flash de dégâts, message
//! de ramassage et aide.

use bevy::{prelude::*, ui::Display};

use ironwake_core::{WeaponId, pickups::CollectedGain};

use crate::{
    assets::WeaponCatalogue,
    combat::{HitConfirmed, PlayerDamaged, Vitals},
    pickups::PickupCollected,
    player::Player,
    stats::RunStats,
    ui::theme,
    weapons::WeaponLoadout,
};

/// Durée d'affichage du message de ramassage, en secondes.
const PICKUP_HINT_SECS: f32 = 1.4;

#[derive(Component)]
struct Crosshair {
    flash: f32,
    kill: bool,
}

#[derive(Component)]
struct AmmoText;

#[derive(Component)]
struct WeaponNameText;

#[derive(Component)]
struct HealthText;

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct ReloadHint;

/// Conteneur du bandeau « VAGUE n  ELIMINES m » (visible en Survie seulement).
#[derive(Component)]
struct WaveLabel;

/// Texte du bandeau de vague.
#[derive(Component)]
struct WaveText;

/// Voile rouge bref affiché quand le joueur est touché.
#[derive(Component)]
struct DamageFlash {
    energy: f32,
}

/// Conteneur du message de ramassage (« MUNITIONS +30 », « SOIN +15 »).
#[derive(Component)]
struct PickupHint {
    flash: f32,
}

/// Texte du message de ramassage.
#[derive(Component)]
struct PickupHintText;

/// Construit le HUD au début de la partie (détruit automatiquement en quittant `Playing`).
pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        DespawnOnExit(crate::app_state::AppState::Playing),
        Name::new("HUD"),
        children![
            // Flash de dégâts, derrière les autres éléments du HUD.
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.85, 0.05, 0.05, 0.0)),
                DamageFlash { energy: 0.0 },
            ),
            // Viseur + indicateur de rechargement, centrés à l'écran.
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: px(6),
                    ..default()
                },
                children![
                    (
                        Text::new("+"),
                        TextFont {
                            font_size: FontSize::Px(34.0),
                            ..default()
                        },
                        TextColor(theme::TEXT),
                        Crosshair {
                            flash: 0.0,
                            kill: false,
                        },
                    ),
                    (
                        Node {
                            display: Display::None,
                            ..default()
                        },
                        ReloadHint,
                        children![(
                            Text::new("RECHARGEMENT..."),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(theme::ACCENT),
                        )],
                    ),
                ],
            ),
            // Bandeau de vague (mode Survie), en haut au centre.
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: px(18),
                    left: px(0),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                WaveLabel,
                children![(
                    Text::new("VAGUE 0   ELIMINES 0"),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(theme::TEXT),
                    WaveText,
                )],
            ),
            // Message de ramassage, au-dessus de l'aide aux commandes.
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: px(64),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                PickupHint { flash: 0.0 },
                children![(
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(theme::ACCENT_HOVER),
                    PickupHintText,
                )],
            ),
            // Vie, en bas à gauche.
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(24),
                    bottom: px(24),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                },
                children![
                    (
                        Text::new("VIE 100"),
                        TextFont {
                            font_size: FontSize::Px(22.0),
                            ..default()
                        },
                        TextColor(theme::TEXT),
                        HealthText,
                    ),
                    (
                        Node {
                            width: px(220),
                            height: px(10),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                        children![(
                            Node {
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(theme::ACCENT),
                            HealthBarFill,
                        )],
                    ),
                ],
            ),
            // Arme et munitions, en bas à droite.
            (
                Node {
                    position_type: PositionType::Absolute,
                    right: px(24),
                    bottom: px(24),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: px(2),
                    ..default()
                },
                children![
                    (
                        Text::new("P-12 Sidearm"),
                        TextFont {
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(theme::TEXT_DIM),
                        WeaponNameText,
                    ),
                    (
                        Text::new("12 / 60"),
                        TextFont {
                            font_size: FontSize::Px(34.0),
                            ..default()
                        },
                        TextColor(theme::TEXT),
                        AmmoText,
                    ),
                ],
            ),
            // Aide aux commandes, en bas au centre.
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    bottom: px(24),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![(
                    Text::new("Echap : pause"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(theme::TEXT_DIM),
                )],
            ),
        ],
    ));
}

/// Met à jour vie, nom de l'arme et munitions.
pub fn update_hud(
    catalogue: Res<WeaponCatalogue>,
    player: Query<(&WeaponLoadout, &Vitals, &Player)>,
    mut ammo_text: Query<&mut Text, (With<AmmoText>, Without<WeaponNameText>, Without<HealthText>)>,
    mut name_text: Query<&mut Text, (With<WeaponNameText>, Without<AmmoText>, Without<HealthText>)>,
    mut health_text: Query<
        &mut Text,
        (With<HealthText>, Without<AmmoText>, Without<WeaponNameText>),
    >,
    mut health_bar: Query<&mut Node, With<HealthBarFill>>,
) {
    let Ok((loadout, vitals, _player)) = player.single() else {
        return;
    };

    let index = loadout.arsenal.current_index();
    let weapon_id = WeaponId::ALL[index];
    let spec = catalogue.get(weapon_id);
    let state = loadout.arsenal.current();

    for mut text in &mut ammo_text {
        **text = format!("{} / {}", state.magazine(), state.reserve());
    }
    for mut text in &mut name_text {
        **text = spec.name.clone();
    }
    for mut text in &mut health_text {
        **text = format!("VIE {}", vitals.current().ceil() as i32);
    }
    for mut node in &mut health_bar {
        node.width = percent(vitals.fraction() * 100.0);
    }
}

/// Affiche « RECHARGEMENT... » sous le viseur pendant un rechargement.
pub fn update_reload_hint(
    player: Query<&WeaponLoadout, With<Player>>,
    mut hints: Query<&mut Node, With<ReloadHint>>,
) {
    let Ok(loadout) = player.single() else {
        return;
    };
    let reloading = loadout.arsenal.current().is_reloading();
    for mut node in &mut hints {
        node.display = if reloading {
            Display::Flex
        } else {
            Display::None
        };
    }
}

/// Fait clignoter le viseur quand un tir touche (orange) ou élimine (rouge).
pub fn update_crosshair(
    time: Res<Time>,
    mut hits: MessageReader<HitConfirmed>,
    mut crosshair: Query<(&mut Crosshair, &mut TextColor)>,
) {
    let Ok((mut crosshair, mut color)) = crosshair.single_mut() else {
        // Sans HUD (menu, chargement), on consomme quand même les messages.
        let _ = hits.read().count();
        return;
    };

    for hit in hits.read() {
        crosshair.flash = if hit.killed { 0.22 } else { 0.12 };
        crosshair.kill = hit.killed;
    }

    if crosshair.flash > 0.0 {
        crosshair.flash = (crosshair.flash - time.delta_secs()).max(0.0);
        color.0 = if crosshair.kill {
            theme::DANGER
        } else {
            theme::ACCENT_HOVER
        };
    } else {
        color.0 = theme::TEXT;
    }
}

/// Affiche le numéro de vague et le nombre d'éliminations (mode Survie uniquement).
pub fn update_wave_hud(
    stats: Res<RunStats>,
    mut labels: Query<&mut Node, With<WaveLabel>>,
    mut texts: Query<&mut Text, With<WaveText>>,
) {
    let visible = stats.wave_reached > 0;
    for mut node in &mut labels {
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !visible {
        return;
    }
    for mut text in &mut texts {
        **text = format!("VAGUE {}   ELIMINES {}", stats.wave_reached, stats.kills);
    }
}

/// Affiche brièvement « MUNITIONS +n » ou « SOIN +n » quand un objet est ramassé.
pub fn update_pickup_hint(
    time: Res<Time>,
    mut collected: MessageReader<PickupCollected>,
    mut hints: Query<(&mut PickupHint, &mut Node)>,
    mut texts: Query<&mut Text, With<PickupHintText>>,
) {
    let Ok((mut hint, mut node)) = hints.single_mut() else {
        // Sans HUD (menu, chargement), on consomme quand même les messages.
        let _ = collected.read().count();
        return;
    };
    for event in collected.read() {
        hint.flash = PICKUP_HINT_SECS;
        for mut text in &mut texts {
            **text = match event.gain {
                CollectedGain::Ammo(rounds) => format!("{} +{}", event.kind.label(), rounds),
                CollectedGain::Health(points) => {
                    format!("{} +{}", event.kind.label(), points.ceil() as i32)
                }
            };
        }
    }
    if hint.flash > 0.0 {
        hint.flash = (hint.flash - time.delta_secs()).max(0.0);
    }
    node.display = if hint.flash > 0.0 {
        Display::Flex
    } else {
        Display::None
    };
}

/// Voile rouge bref quand le joueur est touché (décroît en ~0,4 s).
pub fn update_damage_flash(
    time: Res<Time>,
    mut hits: MessageReader<PlayerDamaged>,
    mut flash: Query<(&mut DamageFlash, &mut BackgroundColor)>,
) {
    let Ok((mut flash, mut background)) = flash.single_mut() else {
        let _ = hits.read().count();
        return;
    };
    for hit in hits.read() {
        flash.energy = (flash.energy + 0.35 + hit.amount * 0.015).min(1.0);
    }
    if flash.energy > 0.0 {
        flash.energy = (flash.energy - time.delta_secs() * 2.8).max(0.0);
    }
    background.0 = Color::srgba(0.85, 0.05, 0.05, flash.energy * 0.38);
}
