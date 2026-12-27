//! Inventaire d'armes du joueur : états des armes et emplacement actif.

use crate::weapon::{WeaponSpec, WeaponState};

/// Ensemble des armes transportées par le joueur.
///
/// Les emplacements suivent l'ordre de `WeaponId::ALL` (1 : pistolet,
/// 2 : fusil, 3 : SMG, 4 : fusil à pompe).
#[derive(Debug, Clone, PartialEq)]
pub struct Arsenal {
    slots: Vec<WeaponState>,
    current: usize,
}

impl Arsenal {
    /// Crée un arsenal à partir des caractéristiques, dans l'ordre des emplacements.
    pub fn new(specs: &[WeaponSpec]) -> Self {
        Self {
            slots: specs.iter().map(WeaponState::new).collect(),
            current: 0,
        }
    }

    /// Nombre d'armes transportées.
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Emplacement actif (0 à `len() - 1`).
    pub fn current_index(&self) -> usize {
        self.current
    }

    /// État de l'arme active.
    pub fn current(&self) -> &WeaponState {
        &self.slots[self.current]
    }

    /// État mutable de l'arme active.
    pub fn current_mut(&mut self) -> &mut WeaponState {
        &mut self.slots[self.current]
    }

    /// État d'un emplacement donné.
    pub fn slot(&self, index: usize) -> Option<&WeaponState> {
        self.slots.get(index)
    }

    /// Change d'arme. Retourne `false` si l'emplacement n'existe pas ou est déjà actif.
    pub fn switch_to(&mut self, index: usize) -> bool {
        if index < self.slots.len() && index != self.current {
            self.current = index;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::builtin_specs;

    #[test]
    fn starts_on_slot_zero_with_full_weapons() {
        let specs = builtin_specs();
        let arsenal = Arsenal::new(&specs);
        assert_eq!(arsenal.len(), 4);
        assert_eq!(arsenal.current_index(), 0);
        assert_eq!(arsenal.current().magazine(), specs[0].magazine_size);
    }

    #[test]
    fn switching_changes_current_slot() {
        let specs = builtin_specs();
        let mut arsenal = Arsenal::new(&specs);
        assert!(arsenal.switch_to(2));
        assert_eq!(arsenal.current_index(), 2);
        assert_eq!(arsenal.current().magazine(), specs[2].magazine_size);
        assert!(!arsenal.switch_to(2), "déjà sur cet emplacement");
        assert!(!arsenal.switch_to(9), "emplacement inexistant");
        assert_eq!(arsenal.current_index(), 2);
    }

    #[test]
    fn empty_arsenal_is_safe_to_query_len() {
        let arsenal = Arsenal::new(&[]);
        assert!(arsenal.is_empty());
        assert_eq!(arsenal.len(), 0);
    }
}
