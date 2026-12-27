//! Réglages utilisateur (ressource globale, valeurs par défaut pour l'instant).
//!
//! La persistance disque (RON, dossier de configuration du système) est le
//! sujet prévu pour `save.rs`. Les systèmes lisent cette ressource via
//! `Res<UserSettings>` ; un écran de réglages en M5 modifiera ses champs.

use bevy::prelude::*;

/// Préférences du joueur.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct UserSettings {
    /// Sensibilité de la souris, en degrés par pixel.
    pub mouse_sensitivity: f32,
    /// Champ de vision en degrés. Attention : Bevy interprète `fov` comme le
    /// FOV **vertical** (75° vertical ≈ 102° horizontal en 16:9).
    pub fov_deg: f32,
    /// Inverse l'axe vertical de la souris.
    pub invert_y: bool,
    /// Volume général dans `[0.0, 1.0]` (utilisé par l'audio en M4).
    pub master_volume: f32,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            mouse_sensitivity: 0.12,
            fov_deg: 75.0,
            invert_y: false,
            master_volume: 0.8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_usable() {
        let settings = UserSettings::default();
        assert!(settings.mouse_sensitivity > 0.0);
        assert!(settings.fov_deg > 40.0 && settings.fov_deg < 140.0);
        assert!((0.0..=1.0).contains(&settings.master_volume));
        assert!(!settings.invert_y);
    }
}
