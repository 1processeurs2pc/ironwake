//! Statistiques de la run en cours (temps, éliminations, score, précision).
//!
//! Alimentées par les systèmes de jeu (`weapons.rs`, `combat.rs`, `enemies.rs`,
//! `survival.rs`) et lues par le HUD et l'écran de fin de partie.

use bevy::prelude::*;

use crate::{
    app_state::{AppState, gameplay_active},
    enemies::EnemyKilled,
};

/// Statistiques d'une run, remises à zéro à chaque chargement de partie.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct RunStats {
    /// Temps de jeu effectif (hors pause et hors fin de partie), en secondes.
    pub time_secs: f32,
    /// Ennemis éliminés.
    pub kills: u32,
    /// Score cumulé (somme des points des ennemis éliminés).
    pub score: u32,
    /// Plus haut numéro de vague atteint (0 en entraînement).
    pub wave_reached: u32,
    /// Projectiles tirés par le joueur (1 par balle, 8 par tir de pompe).
    pub pellets_fired: u32,
    /// Projectiles du joueur ayant touché une cible.
    pub pellets_hit: u32,
}

impl RunStats {
    /// Précision dans `[0, 1]` (0 sans tir).
    pub fn accuracy(&self) -> f32 {
        if self.pellets_fired == 0 {
            0.0
        } else {
            (self.pellets_hit as f32 / self.pellets_fired as f32).clamp(0.0, 1.0)
        }
    }

    /// Précision en pourcentage entier (0 à 100).
    pub fn accuracy_percent(&self) -> u32 {
        (self.accuracy() * 100.0).round() as u32
    }

    /// Temps de jeu formaté `MM:SS`.
    pub fn formatted_time(&self) -> String {
        let total = self.time_secs.max(0.0) as u32;
        format!("{:02}:{:02}", total / 60, total % 60)
    }

    /// Remet toutes les statistiques à zéro.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunStats>()
            .add_systems(OnEnter(AppState::Loading), reset_stats)
            .add_systems(Update, (tick_playtime, count_kills).run_if(gameplay_active));
    }
}

fn reset_stats(mut stats: ResMut<RunStats>) {
    stats.reset();
}

fn tick_playtime(time: Res<Time>, mut stats: ResMut<RunStats>) {
    stats.time_secs += time.delta_secs().min(0.1);
}

fn count_kills(mut killed: MessageReader<EnemyKilled>, mut stats: ResMut<RunStats>) {
    for event in killed.read() {
        stats.kills = stats.kills.saturating_add(1);
        stats.score = stats.score.saturating_add(event.score);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accuracy_handles_zero_shots_and_clamps() {
        let mut stats = RunStats::default();
        assert_eq!(stats.accuracy(), 0.0);
        assert_eq!(stats.accuracy_percent(), 0);
        stats.pellets_fired = 8;
        stats.pellets_hit = 4;
        assert_eq!(stats.accuracy_percent(), 50);
        stats.pellets_hit = 20;
        assert_eq!(stats.accuracy(), 1.0);
    }

    #[test]
    fn time_is_formatted_as_minutes_and_seconds() {
        let mut stats = RunStats::default();
        assert_eq!(stats.formatted_time(), "00:00");
        stats.time_secs = 65.9;
        assert_eq!(stats.formatted_time(), "01:05");
        stats.time_secs = 605.0;
        assert_eq!(stats.formatted_time(), "10:05");
    }

    #[test]
    fn reset_clears_everything() {
        let mut stats = RunStats {
            time_secs: 12.0,
            kills: 3,
            score: 45,
            wave_reached: 2,
            pellets_fired: 30,
            pellets_hit: 12,
        };
        stats.reset();
        assert_eq!(stats, RunStats::default());
    }
}
