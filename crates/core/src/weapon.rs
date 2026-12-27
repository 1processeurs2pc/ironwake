//! Modèle d'arme côté règles : caractéristiques et machine à états de tir.

use serde::{Deserialize, Serialize};

/// Identifiant stable d'une arme. Sert de clé dans le catalogue et les sauvegardes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponId {
    Pistol,
    Rifle,
    Smg,
    Shotgun,
}

impl WeaponId {
    /// Ordre canonique des emplacements (touches 1 à 4).
    pub const ALL: [WeaponId; 4] = [
        WeaponId::Pistol,
        WeaponId::Rifle,
        WeaponId::Smg,
        WeaponId::Shotgun,
    ];

    /// Nom utilisé dans les fichiers de données et les noms de fichiers.
    pub fn as_str(self) -> &'static str {
        match self {
            WeaponId::Pistol => "pistol",
            WeaponId::Rifle => "rifle",
            WeaponId::Smg => "smg",
            WeaponId::Shotgun => "shotgun",
        }
    }

    /// Emplacement d'inventaire (0 à 3).
    pub fn slot(self) -> usize {
        match self {
            WeaponId::Pistol => 0,
            WeaponId::Rifle => 1,
            WeaponId::Smg => 2,
            WeaponId::Shotgun => 3,
        }
    }

    /// Analyse un nom de données (`"rifle"`, `"smg"`, ...).
    pub fn from_data_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.as_str() == name)
    }
}

impl std::fmt::Display for WeaponId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Mode de tir : coup par coup ou automatique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FireMode {
    /// Un tir par pression de la gâchette.
    Semi,
    /// Tir continu tant que la gâchette est maintenue.
    Auto,
}

/// Caractéristiques complètes d'une arme (chargées depuis `*.weapon.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponSpec {
    /// Identifiant de l'arme.
    pub id: WeaponId,
    /// Nom affiché dans le HUD.
    pub name: String,
    /// Munitions dans un chargeur plein.
    pub magazine_size: u32,
    /// Réserve de munitions au maximum (hors chargeur).
    pub reserve_max: u32,
    /// Dégâts par projectile avant chute de dégâts.
    pub damage: f32,
    /// Nombre de projectiles par tir (8 pour le fusil à pompe).
    pub pellets: u8,
    /// Cadence de tir en tirs par minute.
    pub rpm: f32,
    /// Durée d'un rechargement complet, en secondes.
    pub reload_secs: f32,
    /// Dispersion de base en degrés (demi-angle du cône).
    pub spread_deg: f32,
    /// Multiplicateur de dispersion en visée (ADS).
    pub ads_spread_mult: f32,
    /// Recul vertical appliqué à la caméra par tir, en degrés.
    pub recoil_pitch_deg: f32,
    /// Portée maximale des projectiles, en mètres.
    pub range_m: f32,
    /// Distance à partir de laquelle les dégâts commencent à chuter.
    pub falloff_start_m: f32,
    /// Mode de tir.
    pub fire_mode: FireMode,
    /// Multiplicateur de vitesse de déplacement quand l'arme est équipée.
    pub move_speed_mult: f32,
}

impl WeaponSpec {
    /// Intervalle minimal entre deux tirs, en secondes.
    pub fn fire_interval(&self) -> f32 {
        if self.rpm > 0.0 { 60.0 / self.rpm } else { 0.0 }
    }

    /// Dégâts d'un projectile à une distance donnée.
    ///
    /// Les dégâts restent pleins jusqu'à `falloff_start_m`, puis tombent
    /// linéairement jusqu'à 50 % à `range_m`.
    pub fn damage_at(&self, distance: f32) -> f32 {
        if distance <= self.falloff_start_m || self.range_m <= self.falloff_start_m {
            return self.damage;
        }
        if distance >= self.range_m {
            return self.damage * 0.5;
        }
        let t = (distance - self.falloff_start_m) / (self.range_m - self.falloff_start_m);
        self.damage * (1.0 - 0.5 * t)
    }

    /// Dispersion effective en degrés selon que le joueur visé ou non.
    pub fn spread_for_aim(&self, aiming: bool) -> f32 {
        if aiming {
            self.spread_deg * self.ads_spread_mult
        } else {
            self.spread_deg
        }
    }
}

/// Entrées de la gâchette et du rechargement pour un pas de simulation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TriggerState {
    /// Gâchette maintenue.
    pub held: bool,
    /// Gâchette pressée pendant ce pas (front montant).
    pub pressed: bool,
    /// Touche de rechargement pressée pendant ce pas.
    pub reload_pressed: bool,
}

/// Phase courante de l'arme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeaponPhase {
    /// Prête à tirer.
    Ready,
    /// Entre deux tirs (cadence).
    Cooldown { remaining: f32 },
    /// Rechargement en cours.
    Reloading { remaining: f32 },
}

/// Événements émis par `WeaponState::tick`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeaponEvent {
    /// Un coup est parti : le jeu doit lancer `pellets` rayons et appliquer les dégâts.
    Fired,
    /// Culasse à vide : aucun coup, rechargement automatique si possible.
    DryFire,
    /// Un rechargement démarre.
    ReloadStarted { duration: f32 },
    /// Rechargement terminé, chargeur et réserve mis à jour.
    ReloadFinished { magazine: u32, reserve: u32 },
}

/// État dynamique d'une arme : munitions et phase.
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponState {
    magazine: u32,
    reserve: u32,
    phase: WeaponPhase,
}

impl WeaponState {
    /// Arme prête, chargeur plein et réserve au maximum.
    pub fn new(spec: &WeaponSpec) -> Self {
        Self {
            magazine: spec.magazine_size,
            reserve: spec.reserve_max,
            phase: WeaponPhase::Ready,
        }
    }

    pub fn magazine(&self) -> u32 {
        self.magazine
    }

    pub fn reserve(&self) -> u32 {
        self.reserve
    }

    pub fn phase(&self) -> WeaponPhase {
        self.phase
    }

    pub fn is_reloading(&self) -> bool {
        matches!(self.phase, WeaponPhase::Reloading { .. })
    }

    /// Progression du rechargement dans `[0.0, 1.0]` (0.0 hors rechargement).
    pub fn reload_progress(&self, spec: &WeaponSpec) -> f32 {
        match self.phase {
            WeaponPhase::Reloading { remaining } if spec.reload_secs > 0.0 => {
                (1.0 - remaining / spec.reload_secs).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// Vrai si un rechargement peut démarrer (chargeur incomplet et réserve non vide).
    pub fn can_reload(&self, spec: &WeaponSpec) -> bool {
        self.magazine < spec.magazine_size && self.reserve > 0
    }

    /// Ajoute des munitions à la réserve (ramassages), sans dépasser `reserve_max`.
    pub fn add_reserve(&mut self, amount: u32, spec: &WeaponSpec) -> u32 {
        let before = self.reserve;
        self.reserve = self.reserve.saturating_add(amount).min(spec.reserve_max);
        self.reserve - before
    }

    /// Avance la machine à états d'un pas de durée `dt` et retourne les événements produits.
    ///
    /// Règles :
    /// - un rechargement en cours bloque tir et rechargement ;
    /// - le rechargement termine toujours, même sans nouvelle entrée ;
    /// - en mode `Semi`, il faut une nouvelle pression de gâchette par tir ;
    /// - tirer à vide déclenche un rechargement automatique si la réserve le permet.
    pub fn tick(&mut self, dt: f32, trigger: TriggerState, spec: &WeaponSpec) -> Vec<WeaponEvent> {
        let mut events = Vec::new();
        let dt = dt.max(0.0);

        match &mut self.phase {
            WeaponPhase::Cooldown { remaining } => {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    self.phase = WeaponPhase::Ready;
                }
            }
            WeaponPhase::Reloading { remaining } => {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    let needed = spec.magazine_size.saturating_sub(self.magazine);
                    let loaded = needed.min(self.reserve);
                    self.magazine += loaded;
                    self.reserve -= loaded;
                    self.phase = WeaponPhase::Ready;
                    events.push(WeaponEvent::ReloadFinished {
                        magazine: self.magazine,
                        reserve: self.reserve,
                    });
                }
                return events;
            }
            WeaponPhase::Ready => {}
        }

        if trigger.reload_pressed && self.can_reload(spec) {
            self.begin_reload(spec);
            events.push(WeaponEvent::ReloadStarted {
                duration: spec.reload_secs,
            });
            return events;
        }

        if self.phase != WeaponPhase::Ready {
            return events;
        }

        let wants_fire = match spec.fire_mode {
            FireMode::Semi => trigger.pressed,
            FireMode::Auto => trigger.held || trigger.pressed,
        };
        if !wants_fire {
            return events;
        }

        if self.magazine == 0 {
            events.push(WeaponEvent::DryFire);
            if self.can_reload(spec) {
                self.begin_reload(spec);
                events.push(WeaponEvent::ReloadStarted {
                    duration: spec.reload_secs,
                });
            }
            return events;
        }

        self.magazine -= 1;
        events.push(WeaponEvent::Fired);
        if spec.fire_interval() > 0.0 {
            self.phase = WeaponPhase::Cooldown {
                remaining: spec.fire_interval(),
            };
        }
        events
    }

    fn begin_reload(&mut self, spec: &WeaponSpec) {
        self.phase = WeaponPhase::Reloading {
            remaining: spec.reload_secs.max(0.0),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::builtin_spec;

    fn rifle() -> WeaponSpec {
        builtin_spec(WeaponId::Rifle)
    }

    fn semi_press() -> TriggerState {
        TriggerState {
            held: false,
            pressed: true,
            reload_pressed: false,
        }
    }

    fn held() -> TriggerState {
        TriggerState {
            held: true,
            pressed: false,
            reload_pressed: false,
        }
    }

    #[test]
    fn semi_auto_fires_one_shot_per_press() {
        let spec = builtin_spec(WeaponId::Pistol);
        let mut state = WeaponState::new(&spec);
        let events = state.tick(1.0 / 60.0, semi_press(), &spec);
        assert_eq!(events, vec![WeaponEvent::Fired]);
        assert_eq!(state.magazine(), spec.magazine_size - 1);

        // Gâchette maintenue : pas de nouveau tir en semi.
        let mut events = Vec::new();
        for _ in 0..30 {
            events.extend(state.tick(1.0 / 60.0, held(), &spec));
        }
        assert!(events.is_empty());
        assert_eq!(state.magazine(), spec.magazine_size - 1);

        // Nouvelle pression après la cadence : nouveau tir.
        let events = state.tick(1.0 / 60.0, semi_press(), &spec);
        assert_eq!(events, vec![WeaponEvent::Fired]);
    }

    #[test]
    fn auto_respects_fire_rate() {
        let spec = rifle(); // 600 tr/min => 0,1 s entre deux tirs
        let mut state = WeaponState::new(&spec);
        let start_mag = state.magazine();
        let mut shots = 0;
        // 1 seconde à 60 Hz en maintenant la gâchette.
        for _ in 0..60 {
            for event in state.tick(1.0 / 60.0, held(), &spec) {
                if event == WeaponEvent::Fired {
                    shots += 1;
                }
            }
        }
        assert!((9..=11).contains(&shots), "tirs en 1 s : {shots}");
        assert_eq!(state.magazine(), start_mag - shots);
    }

    #[test]
    fn reload_moves_rounds_from_reserve() {
        let spec = builtin_spec(WeaponId::Pistol);
        let mut state = WeaponState::new(&spec);
        // Vide 5 balles.
        let mut cooldown = 0.0;
        for _ in 0..5 {
            while state.phase() != WeaponPhase::Ready {
                state.tick(0.05, TriggerState::default(), &spec);
            }
            let events = state.tick(0.0, semi_press(), &spec);
            assert_eq!(events, vec![WeaponEvent::Fired]);
            cooldown += 1.0;
        }
        assert!(cooldown > 0.0);
        assert_eq!(state.magazine(), spec.magazine_size - 5);

        let events = state.tick(
            0.0,
            TriggerState {
                reload_pressed: true,
                ..TriggerState::default()
            },
            &spec,
        );
        assert_eq!(
            events,
            vec![WeaponEvent::ReloadStarted {
                duration: spec.reload_secs
            }]
        );
        assert!(state.is_reloading());

        // Pendant le rechargement, impossible de tirer.
        let events = state.tick(spec.reload_secs * 0.5, semi_press(), &spec);
        assert!(events.is_empty());
        assert!((state.reload_progress(&spec) - 0.5).abs() < 1e-4);

        let events = state.tick(spec.reload_secs, TriggerState::default(), &spec);
        assert_eq!(
            events,
            vec![WeaponEvent::ReloadFinished {
                magazine: spec.magazine_size,
                reserve: spec.reserve_max - 5,
            }]
        );
        assert_eq!(state.phase(), WeaponPhase::Ready);
    }

    #[test]
    fn reload_partial_when_reserve_is_low() {
        let mut spec = builtin_spec(WeaponId::Rifle);
        spec.magazine_size = 10;
        spec.reserve_max = 3;
        let mut state = WeaponState::new(&spec);
        state.magazine = 0;
        state.reserve = 3;
        state.tick(
            0.0,
            TriggerState {
                reload_pressed: true,
                ..TriggerState::default()
            },
            &spec,
        );
        let events = state.tick(spec.reload_secs + 0.01, TriggerState::default(), &spec);
        assert_eq!(
            events,
            vec![WeaponEvent::ReloadFinished {
                magazine: 3,
                reserve: 0
            }]
        );
    }

    #[test]
    fn full_magazine_cannot_reload() {
        let spec = rifle();
        let mut state = WeaponState::new(&spec);
        let events = state.tick(
            0.0,
            TriggerState {
                reload_pressed: true,
                ..TriggerState::default()
            },
            &spec,
        );
        assert!(events.is_empty());
        assert!(!state.is_reloading());
    }

    #[test]
    fn empty_magazine_dry_fires_and_reloads_automatically() {
        let spec = builtin_spec(WeaponId::Shotgun);
        let mut state = WeaponState::new(&spec);
        state.magazine = 0;
        let events = state.tick(0.0, semi_press(), &spec);
        assert_eq!(
            events,
            vec![
                WeaponEvent::DryFire,
                WeaponEvent::ReloadStarted {
                    duration: spec.reload_secs
                }
            ]
        );
        assert!(state.is_reloading());
    }

    #[test]
    fn empty_weapon_without_reserve_only_dry_fires() {
        let spec = builtin_spec(WeaponId::Shotgun);
        let mut state = WeaponState::new(&spec);
        state.magazine = 0;
        state.reserve = 0;
        // Le fusil à pompe est en mode semi : une pression = une tentative de tir.
        let events = state.tick(0.0, semi_press(), &spec);
        assert_eq!(events, vec![WeaponEvent::DryFire]);
        assert_eq!(state.phase(), WeaponPhase::Ready);
    }

    #[test]
    fn damage_falls_off_after_threshold() {
        let spec = rifle();
        assert_eq!(spec.damage_at(0.0), spec.damage);
        assert_eq!(spec.damage_at(spec.falloff_start_m), spec.damage);
        assert_eq!(spec.damage_at(spec.range_m * 2.0), spec.damage * 0.5);
        let mid = (spec.falloff_start_m + spec.range_m) * 0.5;
        assert!((spec.damage_at(mid) - spec.damage * 0.75).abs() < 1e-4);
    }

    #[test]
    fn aim_reduces_spread() {
        let spec = builtin_spec(WeaponId::Smg);
        assert!(spec.spread_for_aim(true) < spec.spread_for_aim(false));
        assert_eq!(spec.spread_for_aim(false), spec.spread_deg);
    }

    #[test]
    fn add_reserve_is_clamped() {
        let spec = builtin_spec(WeaponId::Pistol);
        let mut state = WeaponState::new(&spec);
        state.reserve = spec.reserve_max - 4;
        assert_eq!(state.add_reserve(10, &spec), 4);
        assert_eq!(state.reserve(), spec.reserve_max);
    }
}
