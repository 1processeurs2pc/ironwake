//! Sauvegarde — emplacement réservé (étape M5 du plan).
//!
//! Ce module persistera `UserSettings` et la progression dans un fichier RON
//! versionné, rangé dans le dossier de configuration du système. Il sera
//! aussi le point d'entrée des sauvegardes de partie (checkpoints, réglages).

use bevy::prelude::*;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, _app: &mut App) {
        // Aucun système pour l'instant : le squelette compile et tourne tel quel.
    }
}
