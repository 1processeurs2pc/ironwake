//! Points de vie et application des dégâts.

use serde::{Deserialize, Serialize};

/// Résultat d'une tentative de dégâts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageResult {
    /// Dégâts réellement appliqués (bornés par les PV restants).
    pub dealt: f32,
    /// Vrai si la cible était vivante avant le coup et ne l'est plus après.
    pub killed: bool,
}

/// Points de vie d'une entité (joueur, ennemi, cible d'entraînement).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Health {
    current: f32,
    max: f32,
}

impl Health {
    /// Crée des PV pleins. Une valeur maximale négative est ramenée à zéro.
    pub fn new(max: f32) -> Self {
        let max = max.max(0.0);
        Self { current: max, max }
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    /// Fraction de PV restants dans `[0.0, 1.0]` (0.0 si le maximum est nul).
    pub fn fraction(&self) -> f32 {
        if self.max <= 0.0 {
            0.0
        } else {
            (self.current / self.max).clamp(0.0, 1.0)
        }
    }

    pub fn is_alive(&self) -> bool {
        self.current > 0.0
    }

    /// Applique des dégâts. Les valeurs négatives ou nulles sont ignorées.
    pub fn apply_damage(&mut self, amount: f32) -> DamageResult {
        let was_alive = self.is_alive();
        let dealt = amount.max(0.0).min(self.current);
        self.current -= dealt;
        DamageResult {
            dealt,
            killed: was_alive && !self.is_alive(),
        }
    }

    /// Rend des PV sans dépasser le maximum. Retourne les PV réellement rendus.
    pub fn heal(&mut self, amount: f32) -> f32 {
        let healed = amount.max(0.0).min(self.max - self.current);
        self.current += healed;
        healed
    }

    /// Remet les PV au maximum.
    pub fn reset(&mut self) {
        self.current = self.max;
    }

    /// Change le maximum et ramène les PV courants dans les bornes.
    pub fn set_max(&mut self, max: f32) {
        self.max = max.max(0.0);
        self.current = self.current.min(self.max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_reduces_health_and_can_kill() {
        let mut hp = Health::new(100.0);
        let first = hp.apply_damage(30.0);
        assert_eq!(first.dealt, 30.0);
        assert!(!first.killed);
        assert_eq!(hp.current(), 70.0);

        let second = hp.apply_damage(90.0);
        assert_eq!(second.dealt, 70.0);
        assert!(second.killed);
        assert!(!hp.is_alive());
        assert_eq!(hp.fraction(), 0.0);
    }

    #[test]
    fn hitting_a_dead_target_is_ignored() {
        let mut hp = Health::new(10.0);
        hp.apply_damage(10.0);
        let result = hp.apply_damage(5.0);
        assert_eq!(result.dealt, 0.0);
        assert!(!result.killed);
    }

    #[test]
    fn negative_damage_is_ignored() {
        let mut hp = Health::new(50.0);
        let result = hp.apply_damage(-20.0);
        assert_eq!(result.dealt, 0.0);
        assert_eq!(hp.current(), 50.0);
    }

    #[test]
    fn heal_is_clamped_to_max() {
        let mut hp = Health::new(100.0);
        hp.apply_damage(40.0);
        assert_eq!(hp.heal(25.0), 25.0);
        assert_eq!(hp.heal(100.0), 15.0);
        assert_eq!(hp.current(), 100.0);
    }

    #[test]
    fn reset_restores_full_health() {
        let mut hp = Health::new(80.0);
        hp.apply_damage(80.0);
        hp.reset();
        assert!(hp.is_alive());
        assert_eq!(hp.current(), 80.0);
    }
}
