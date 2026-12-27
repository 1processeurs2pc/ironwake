//! Directeur de vagues du mode Survie : budget croissant, plafond d'ennemis
//! actifs, répit entre les vagues. Logique pure, sans position ni rendu.
//!
//! Déroulé d'une vague :
//! 1. `Breather` : compte à rebours (répit, ou délai d'introduction avant la vague 1).
//! 2. `Spawning` : dépense le budget de la vague en demandant des apparitions
//!    (`SpawnRequested`) au rythme de `spawn_interval_secs`, sans dépasser
//!    `max_active` ennemis vivants.
//! 3. `Clearing` : tout est apparu ; attend que `alive == 0` (tous éliminés).
//! 4. `WaveCleared`, puis retour en `Breather` pour la vague suivante.

use crate::enemy::{EnemyKind, builtin_enemy_spec};
use crate::rng::Rng;

/// Réglages du directeur de vagues.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveConfig {
    /// Délai avant la première vague, en secondes.
    pub start_delay_secs: f32,
    /// Répit entre deux vagues, en secondes.
    pub breather_secs: f32,
    /// Délai minimal entre deux apparitions, en secondes.
    pub spawn_interval_secs: f32,
    /// Budget de la vague 1 (points).
    pub base_budget: u32,
    /// Points de budget ajoutés à chaque vague.
    pub budget_growth: u32,
    /// Nombre maximal d'ennemis vivants en même temps.
    pub max_active: usize,
}

impl Default for WaveConfig {
    fn default() -> Self {
        Self {
            start_delay_secs: 2.0,
            breather_secs: 4.0,
            spawn_interval_secs: 0.9,
            base_budget: 3,
            budget_growth: 2,
            max_active: 10,
        }
    }
}

impl WaveConfig {
    /// Budget de la vague `wave` (la numérotation commence à 1).
    pub fn budget_for_wave(&self, wave: u32) -> u32 {
        self.base_budget
            .saturating_add(self.budget_growth.saturating_mul(wave.saturating_sub(1)))
    }
}

/// Phase courante du directeur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WavePhase {
    /// Répit (ou délai d'introduction) avant la prochaine vague.
    Breather { remaining: f32 },
    /// Apparitions en cours : budget restant et compte à rebours du prochain ennemi.
    Spawning {
        remaining_budget: u32,
        spawn_timer: f32,
    },
    /// Tous les ennemis de la vague sont apparus ; attente de leur élimination.
    Clearing,
}

/// Événements émis par `WaveDirector::tick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveEvent {
    /// Une nouvelle vague commence (le budget est celui de la vague).
    WaveStarted { wave: u32, budget: u32 },
    /// Demande de faire apparaître un ennemi de ce type.
    SpawnRequested { kind: EnemyKind, wave: u32 },
    /// Tous les ennemis de la vague sont morts.
    WaveCleared { wave: u32 },
}

/// Directeur de vagues déterministe.
#[derive(Debug, Clone)]
pub struct WaveDirector {
    config: WaveConfig,
    rng: Rng,
    wave: u32,
    phase: WavePhase,
    kills: u32,
}

impl WaveDirector {
    /// Crée un directeur : la première vague démarre après `start_delay_secs`.
    pub fn new(config: WaveConfig, seed: u64) -> Self {
        Self {
            config,
            rng: Rng::new(seed),
            wave: 0,
            phase: WavePhase::Breather {
                remaining: config.start_delay_secs.max(0.0),
            },
            kills: 0,
        }
    }

    pub fn config(&self) -> &WaveConfig {
        &self.config
    }

    /// Numéro de la vague en cours (0 avant la première).
    pub fn wave(&self) -> u32 {
        self.wave
    }

    pub fn phase(&self) -> WavePhase {
        self.phase
    }

    /// Nombre d'ennemis éliminés enregistrés via [`WaveDirector::register_kill`].
    pub fn kills(&self) -> u32 {
        self.kills
    }

    /// Signale l'élimination d'un ennemi (statistiques).
    pub fn register_kill(&mut self) {
        self.kills = self.kills.saturating_add(1);
    }

    /// Avance le directeur d'un pas de durée `dt`, avec `alive` ennemis vivants.
    ///
    /// Au plus une apparition est demandée par pas ; le compte à rebours repart
    /// alors de `spawn_interval_secs`. Le budget d'une vague est toujours
    /// dépensable en entier (le Rôdeur coûte 1 point).
    pub fn tick(&mut self, dt: f32, alive: usize) -> Vec<WaveEvent> {
        let mut events = Vec::new();
        let dt = dt.max(0.0);

        match &mut self.phase {
            WavePhase::Breather { remaining } => {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    self.wave = self.wave.saturating_add(1);
                    let budget = self.config.budget_for_wave(self.wave);
                    self.phase = WavePhase::Spawning {
                        remaining_budget: budget,
                        spawn_timer: 0.0,
                    };
                    events.push(WaveEvent::WaveStarted {
                        wave: self.wave,
                        budget,
                    });
                }
            }
            WavePhase::Spawning {
                remaining_budget,
                spawn_timer,
            } => {
                *spawn_timer -= dt;
                if *spawn_timer <= 0.0 && *remaining_budget > 0 && alive < self.config.max_active {
                    if let Some(kind) = choose_kind(&mut self.rng, *remaining_budget) {
                        let cost = builtin_enemy_spec(kind).wave_cost;
                        *remaining_budget = remaining_budget.saturating_sub(cost);
                        *spawn_timer = self.config.spawn_interval_secs.max(0.0);
                        events.push(WaveEvent::SpawnRequested {
                            kind,
                            wave: self.wave,
                        });
                    } else {
                        // Aucun archétype abordable : on abandonne le budget restant.
                        *remaining_budget = 0;
                    }
                }
                if *remaining_budget == 0 {
                    self.phase = WavePhase::Clearing;
                }
            }
            WavePhase::Clearing => {
                if alive == 0 {
                    events.push(WaveEvent::WaveCleared { wave: self.wave });
                    self.phase = WavePhase::Breather {
                        remaining: self.config.breather_secs,
                    };
                }
            }
        }

        events
    }
}

/// Choix de l'archétype à faire apparaître pour un budget restant donné
/// (uniforme parmi les archétypes abordables).
fn choose_kind(rng: &mut Rng, remaining_budget: u32) -> Option<EnemyKind> {
    let affordable: Vec<EnemyKind> = EnemyKind::ALL
        .iter()
        .copied()
        .filter(|kind| builtin_enemy_spec(*kind).wave_cost <= remaining_budget)
        .collect();
    if affordable.is_empty() {
        return None;
    }
    let index = (rng.next_u32() as usize) % affordable.len();
    Some(affordable[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fast_config() -> WaveConfig {
        WaveConfig {
            start_delay_secs: 1.0,
            breather_secs: 2.0,
            spawn_interval_secs: 0.5,
            base_budget: 3,
            budget_growth: 2,
            max_active: 10,
        }
    }

    #[test]
    fn budget_grows_linearly_with_wave_number() {
        let config = fast_config();
        assert_eq!(config.budget_for_wave(1), 3);
        assert_eq!(config.budget_for_wave(2), 5);
        assert_eq!(config.budget_for_wave(3), 7);
        assert_eq!(
            config.budget_for_wave(0),
            3,
            "la vague 0 reste au budget de base"
        );
        let default = WaveConfig::default();
        assert!(default.max_active >= 4);
        assert!(default.spawn_interval_secs > 0.0);
        assert!(default.breather_secs > 0.0);
    }

    #[test]
    fn first_wave_starts_after_start_delay() {
        let mut director = WaveDirector::new(fast_config(), 7);
        assert_eq!(director.wave(), 0);
        assert!(director.tick(0.5, 0).is_empty());
        let events = director.tick(0.6, 0);
        assert_eq!(events, vec![WaveEvent::WaveStarted { wave: 1, budget: 3 }]);
        assert_eq!(director.wave(), 1);
        assert!(matches!(
            director.phase(),
            WavePhase::Spawning {
                remaining_budget: 3,
                ..
            }
        ));
    }

    #[test]
    fn wave_spends_its_whole_budget_at_spawn_interval() {
        let config = fast_config();
        let mut director = WaveDirector::new(config, 11);
        director.tick(config.start_delay_secs, 0); // démarre la vague 1

        let mut spawned: Vec<(EnemyKind, f32)> = Vec::new();
        let mut elapsed = 0.0_f32;
        let dt = 0.1;
        for _ in 0..200 {
            let events = director.tick(dt, 0);
            elapsed += dt;
            for event in events {
                if let WaveEvent::SpawnRequested { kind, wave } = event {
                    assert_eq!(wave, 1);
                    spawned.push((kind, elapsed));
                }
            }
            if director.phase() == WavePhase::Clearing {
                break;
            }
        }
        assert_eq!(director.phase(), WavePhase::Clearing);
        assert!(!spawned.is_empty());
        let total_cost: u32 = spawned
            .iter()
            .map(|(kind, _)| builtin_enemy_spec(*kind).wave_cost)
            .sum();
        assert_eq!(
            total_cost,
            config.budget_for_wave(1),
            "budget entièrement dépensé"
        );
        // Les apparitions sont espacées d'au moins l'intervalle (à la tolérance d'un pas près).
        for pair in spawned.windows(2) {
            let gap = pair[1].1 - pair[0].1;
            assert!(
                gap >= config.spawn_interval_secs - dt - 1e-4,
                "intervalle trop court : {gap}"
            );
        }
    }

    #[test]
    fn active_cap_delays_spawns_until_slots_free_up() {
        let config = WaveConfig {
            start_delay_secs: 0.0,
            spawn_interval_secs: 0.25,
            base_budget: 6,
            budget_growth: 0,
            max_active: 2,
            ..fast_config()
        };
        let mut director = WaveDirector::new(config, 5);
        director.tick(0.0, 0); // démarre la vague

        let mut spawns = 0;
        // Plafond atteint (2 vivants) : plus aucune apparition pendant 5 s.
        for _ in 0..200 {
            for event in director.tick(0.05, 2) {
                if matches!(event, WaveEvent::SpawnRequested { .. }) {
                    spawns += 1;
                }
            }
        }
        assert_eq!(spawns, 0, "aucune apparition au-dessus du plafond");
        assert!(matches!(director.phase(), WavePhase::Spawning { .. }));

        // Un slot se libère : une apparition part au pas suivant.
        let events = director.tick(0.05, 1);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, WaveEvent::SpawnRequested { .. }))
        );
    }

    #[test]
    fn cleared_wave_goes_through_breather_before_next_wave() {
        let config = fast_config();
        let mut director = WaveDirector::new(config, 3);
        director.tick(config.start_delay_secs, 0);

        // Vague 1 : on fait apparaître tout le monde (aucun ennemi vivant compté).
        let mut guard = 0;
        while director.phase() != WavePhase::Clearing {
            director.tick(0.5, 0);
            guard += 1;
            assert!(guard < 100, "la vague doit se vider");
        }
        assert_eq!(director.wave(), 1);

        // Tant qu'il reste un ennemi vivant, la vague n'est pas terminée.
        assert!(director.tick(0.1, 1).is_empty());
        assert_eq!(director.phase(), WavePhase::Clearing);

        // Dernier ennemi éliminé : vague terminée, répit enclenché.
        let events = director.tick(0.1, 0);
        assert_eq!(events, vec![WaveEvent::WaveCleared { wave: 1 }]);
        assert!(matches!(
            director.phase(),
            WavePhase::Breather { remaining } if (remaining - config.breather_secs).abs() < 1e-4
        ));

        // Pendant le répit : rien.
        let events = director.tick(config.breather_secs * 0.5, 0);
        assert!(events.is_empty());
        assert_eq!(director.wave(), 1);

        // Fin du répit : la vague 2 commence avec un budget plus élevé.
        let events = director.tick(config.breather_secs, 0);
        assert_eq!(events, vec![WaveEvent::WaveStarted { wave: 2, budget: 5 }]);
        assert_eq!(director.wave(), 2);
    }

    #[test]
    fn same_seed_gives_same_spawn_sequence() {
        let config = fast_config();
        let sequence = |seed: u64| {
            let mut director = WaveDirector::new(config, seed);
            director.tick(config.start_delay_secs, 0);
            let mut kinds = Vec::new();
            for _ in 0..200 {
                for event in director.tick(0.5, 0) {
                    if let WaveEvent::SpawnRequested { kind, .. } = event {
                        kinds.push(kind);
                    }
                }
                if director.phase() == WavePhase::Clearing {
                    break;
                }
            }
            kinds
        };
        let a = sequence(42);
        let b = sequence(42);
        assert_eq!(a, b);
        assert!(!a.is_empty());
    }

    #[test]
    fn sizeable_waves_can_include_every_archetype() {
        let config = WaveConfig {
            start_delay_secs: 0.0,
            base_budget: 40,
            ..Default::default()
        };
        let mut director = WaveDirector::new(config, 1234);
        director.tick(0.0, 0);
        let mut seen_stalker = false;
        let mut seen_shooter = false;
        let mut seen_brute = false;
        for _ in 0..500 {
            for event in director.tick(0.5, 0) {
                if let WaveEvent::SpawnRequested { kind, .. } = event {
                    match kind {
                        EnemyKind::Stalker => seen_stalker = true,
                        EnemyKind::Shooter => seen_shooter = true,
                        EnemyKind::Brute => seen_brute = true,
                    }
                }
            }
            if director.phase() == WavePhase::Clearing {
                break;
            }
        }
        assert!(seen_stalker && seen_shooter && seen_brute);
    }

    #[test]
    fn kills_are_counted() {
        let mut director = WaveDirector::new(fast_config(), 1);
        assert_eq!(director.kills(), 0);
        director.register_kill();
        director.register_kill();
        assert_eq!(director.kills(), 2);
    }
}
