//! États de l'application, mode de jeu et conditions de simulation active.

use bevy::prelude::*;

/// États principaux, dans l'ordre du flux de jeu :
/// `MainMenu` → `Loading` → `Playing` (→ `MainMenu`).
///
/// Les entités créées pour un état portent `DespawnOnExit(état)` : elles sont
/// détruites automatiquement quand on quitte cet état.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    /// Menu principal (caméra 2D + interface).
    #[default]
    MainMenu,
    /// Chargement des données et préparation de la partie.
    Loading,
    /// Partie en cours (monde 3D, joueur, HUD).
    Playing,
}

/// Mode de jeu choisi dans le menu principal.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    /// Entraînement libre : cibles fixes, pas d'ennemis.
    #[default]
    Training,
    /// Survie : vagues d'ennemis, mort et relance.
    Survival,
}

/// Pause : une ressource, pas un état.
///
/// Les entités de jeu portent `DespawnOnExit(AppState::Playing)` ; passer par
/// un état `Paused` les détruirait à la mise en pause. La ressource permet de
/// geler la simulation sans démonter le monde.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Paused(pub bool);

/// Fin de partie (joueur éliminé) : ressource, comme la pause.
///
/// Gèle la simulation et déclenche la superposition « ÉLIMINÉ ». Remise à
/// zéro au retour au menu et à l'entrée dans l'état `Loading` (relance).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GameOver(pub bool);

/// Condition de système : vrai uniquement en partie, hors pause et hors fin de partie.
pub fn gameplay_active(
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    game_over: Res<GameOver>,
) -> bool {
    *state.get() == AppState::Playing && !paused.0 && !game_over.0
}

/// Condition de système : inverse de [`gameplay_active`].
pub fn gameplay_inactive(
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    game_over: Res<GameOver>,
) -> bool {
    !gameplay_active(state, paused, game_over)
}

/// Condition de système : le mode de jeu courant est `Survival`.
pub fn survival_mode(mode: Res<GameMode>) -> bool {
    *mode == GameMode::Survival
}

/// Condition de système : le mode de jeu courant est `Training`.
pub fn training_mode(mode: Res<GameMode>) -> bool {
    *mode == GameMode::Training
}
