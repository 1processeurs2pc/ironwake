//! Audio — emplacement réservé (étape M4 du plan).
//!
//! Ce module accueillera les effets (tirs, rechargements, impacts, pas) et
//! l'ambiance. Il écoutera les messages existants (`ShotsFired`,
//! `HitConfirmed`) et les événements d'arme (`WeaponEvent`) sans modifier la
//! simulation. Le volume global viendra de `UserSettings::master_volume`.

use bevy::prelude::*;

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, _app: &mut App) {
        // Aucun système pour l'instant : le squelette compile et tourne tel quel.
    }
}
