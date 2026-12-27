//! Ramassages lâchés par les ennemis : munitions et soins.
//!
//! Logique pure (sans Bevy) : tirage du butin à l'élimination d'un ennemi,
//! durée de vie d'un objet au sol, portée de ramassage et application de
//! l'effet sur la réserve de munitions ou les points de vie du joueur.

use glam::Vec3;

use crate::{
    enemy::EnemyKind,
    health::Health,
    rng::Rng,
    weapon::{WeaponSpec, WeaponState},
};

/// Durée de vie d'un ramassage au sol, en secondes.
pub const PICKUP_LIFETIME_SECS: f32 = 25.0;
/// Distance horizontale (m) en dessous de laquelle le joueur ramasse un objet.
pub const PICKUP_COLLECT_RADIUS: f32 = 1.15;

/// Type de ramassage et son effet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickupKind {
    /// Boîte de munitions : ajoute `magazines` chargeurs à la réserve de l'arme équipée.
    Ammo { magazines: u32 },
    /// Trousse de soin : rend jusqu'à `amount` points de vie.
    Health { amount: f32 },
}

impl PickupKind {
    /// Libellé court (ASCII) pour le HUD et les journaux.
    pub fn label(self) -> &'static str {
        match self {
            PickupKind::Ammo { .. } => "MUNITIONS",
            PickupKind::Health { .. } => "SOIN",
        }
    }
}

/// Table de butin d'un archétype d'ennemi.
///
/// Un seul tirage par élimination : `r < health_chance` ⇒ soin ;
/// `r < health_chance + ammo_chance` ⇒ munitions ; sinon rien.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropTable {
    /// Probabilité de lâcher un soin (0 à 1).
    pub health_chance: f32,
    /// Points de vie rendus par le soin.
    pub health_amount: f32,
    /// Probabilité de lâcher des munitions (0 à 1).
    pub ammo_chance: f32,
    /// Nombre de chargeurs rendus par la boîte de munitions.
    pub ammo_magazines: u32,
}

impl DropTable {
    /// Probabilité totale qu'un ennemi lâche quelque chose.
    pub fn drop_chance(&self) -> f32 {
        self.health_chance + self.ammo_chance
    }

    /// Tire le butin avec le générateur donné (`None` = rien).
    pub fn roll(&self, rng: &mut Rng) -> Option<PickupKind> {
        let r = rng.next_f32();
        if r < self.health_chance {
            Some(PickupKind::Health {
                amount: self.health_amount,
            })
        } else if r < self.health_chance + self.ammo_chance {
            Some(PickupKind::Ammo {
                magazines: self.ammo_magazines,
            })
        } else {
            None
        }
    }
}

/// Table de butin d'un archétype :
/// - Rôdeur : 25 % de munitions (1 chargeur), 5 % de soin (15 PV) ;
/// - Tireur : 34 % de munitions (1 chargeur), 8 % de soin (15 PV) ;
/// - Colosse : 45 % de munitions (2 chargeurs), 25 % de soin (25 PV).
pub fn drop_table(kind: EnemyKind) -> DropTable {
    match kind {
        EnemyKind::Stalker => DropTable {
            health_chance: 0.05,
            health_amount: 15.0,
            ammo_chance: 0.25,
            ammo_magazines: 1,
        },
        EnemyKind::Shooter => DropTable {
            health_chance: 0.08,
            health_amount: 15.0,
            ammo_chance: 0.34,
            ammo_magazines: 1,
        },
        EnemyKind::Brute => DropTable {
            health_chance: 0.25,
            health_amount: 25.0,
            ammo_chance: 0.45,
            ammo_magazines: 2,
        },
    }
}

/// Tire le butin lâché par un ennemi éliminé (`None` = aucun objet).
pub fn roll_drop(kind: EnemyKind, rng: &mut Rng) -> Option<PickupKind> {
    drop_table(kind).roll(rng)
}

/// Objet ramassable posé au sol.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pickup {
    kind: PickupKind,
    position: Vec3,
    time_left: f32,
}

impl Pickup {
    /// Crée un ramassage à la position donnée (celle des pieds de l'ennemi).
    pub fn new(kind: PickupKind, position: Vec3) -> Self {
        Self {
            kind,
            position,
            time_left: PICKUP_LIFETIME_SECS,
        }
    }

    pub fn kind(&self) -> PickupKind {
        self.kind
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// Temps restant avant disparition, en secondes.
    pub fn time_left(&self) -> f32 {
        self.time_left
    }

    /// Vrai si l'objet a expiré et doit disparaître.
    pub fn is_expired(&self) -> bool {
        self.time_left <= 0.0
    }

    /// Avance la durée de vie (`dt` négatif ignoré). Retourne vrai si l'objet expire.
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = dt.max(0.0);
        if self.time_left > 0.0 {
            self.time_left = (self.time_left - dt).max(0.0);
        }
        self.is_expired()
    }

    /// Vrai si le joueur (position des pieds) est à portée de ramassage.
    ///
    /// Seule la distance horizontale compte : sauter au-dessus d'un objet le ramasse.
    pub fn is_in_reach(&self, player_feet: Vec3) -> bool {
        let dx = self.position.x - player_feet.x;
        let dz = self.position.z - player_feet.z;
        dx * dx + dz * dz <= PICKUP_COLLECT_RADIUS * PICKUP_COLLECT_RADIUS
    }
}

/// Gain effectif d'un ramassage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollectedGain {
    /// Munitions ajoutées à la réserve de l'arme équipée.
    Ammo(u32),
    /// Points de vie rendus.
    Health(f32),
}

/// Résultat d'une tentative de ramassage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollectOutcome {
    /// Joueur trop loin : rien ne se passe.
    TooFar,
    /// À portée mais sans effet (réserve ou vie déjà pleine) : l'objet reste au sol.
    NoEffect,
    /// Ramassage effectué : l'objet doit être retiré du sol.
    Collected(CollectedGain),
}

/// Tente de ramasser un objet : vérifie la portée puis applique l'effet.
///
/// - `Health` : soigne `health`, borné au maximum.
/// - `Ammo` : ajoute `magazines × magazine_size` à la réserve de `weapon`
///   (l'arme équipée), borné à `reserve_max`.
pub fn try_collect(
    pickup: &Pickup,
    player_feet: Vec3,
    health: &mut Health,
    weapon: &mut WeaponState,
    spec: &WeaponSpec,
) -> CollectOutcome {
    if !pickup.is_in_reach(player_feet) {
        return CollectOutcome::TooFar;
    }
    match pickup.kind {
        PickupKind::Health { amount } => {
            let healed = health.heal(amount);
            if healed > 0.0 {
                CollectOutcome::Collected(CollectedGain::Health(healed))
            } else {
                CollectOutcome::NoEffect
            }
        }
        PickupKind::Ammo { magazines } => {
            let rounds = magazines.saturating_mul(spec.magazine_size);
            let added = weapon.add_reserve(rounds, spec);
            if added > 0 {
                CollectOutcome::Collected(CollectedGain::Ammo(added))
            } else {
                CollectOutcome::NoEffect
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::builtin_spec;
    use crate::weapon::{TriggerState, WeaponEvent, WeaponId};

    fn rifle() -> WeaponSpec {
        builtin_spec(WeaponId::Rifle)
    }

    fn idle() -> TriggerState {
        TriggerState::default()
    }

    fn press() -> TriggerState {
        TriggerState {
            held: false,
            pressed: true,
            reload_pressed: false,
        }
    }

    fn reload_press() -> TriggerState {
        TriggerState {
            held: false,
            pressed: false,
            reload_pressed: true,
        }
    }

    /// Tire `shots` balles puis recharge : le chargeur est plein et la réserve
    /// a baissé de `shots` (la réserve doit suffire).
    fn drain_reserve(state: &mut WeaponState, spec: &WeaponSpec, shots: u32) {
        for _ in 0..shots {
            state.tick(10.0, idle(), spec);
            let events = state.tick(0.0, press(), spec);
            assert!(events.contains(&WeaponEvent::Fired), "tir attendu");
            if state.magazine() == 0 {
                state.tick(0.0, reload_press(), spec);
                state.tick(spec.reload_secs + 0.01, idle(), spec);
            }
        }
        state.tick(0.0, reload_press(), spec);
        state.tick(spec.reload_secs + 0.01, idle(), spec);
        assert_eq!(state.magazine(), spec.magazine_size, "chargeur plein");
    }

    #[test]
    fn drop_tables_are_coherent() {
        for kind in EnemyKind::ALL {
            let table = drop_table(kind);
            assert!((0.0..=1.0).contains(&table.health_chance));
            assert!((0.0..=1.0).contains(&table.ammo_chance));
            assert!(
                table.drop_chance() <= 1.0 + 1e-6,
                "{kind} : probabilités cumulées > 1"
            );
            assert!(table.health_amount > 0.0);
            assert!(table.ammo_magazines >= 1);
        }
        let stalker = drop_table(EnemyKind::Stalker);
        let brute = drop_table(EnemyKind::Brute);
        assert!(brute.ammo_magazines > stalker.ammo_magazines);
        assert!(brute.health_amount > stalker.health_amount);
        assert!(brute.drop_chance() > stalker.drop_chance());
        assert_eq!(PickupKind::Ammo { magazines: 1 }.label(), "MUNITIONS");
        assert_eq!(PickupKind::Health { amount: 15.0 }.label(), "SOIN");
    }

    #[test]
    fn roll_drop_matches_table_frequencies() {
        let rolls = 40_000_u32;
        for (index, kind) in EnemyKind::ALL.into_iter().enumerate() {
            let table = drop_table(kind);
            let mut rng = Rng::new(0xBEEF_0000 + index as u64);
            let mut heals = 0_u32;
            let mut ammo = 0_u32;
            let mut none = 0_u32;
            for _ in 0..rolls {
                match roll_drop(kind, &mut rng) {
                    Some(PickupKind::Health { amount }) => {
                        assert_eq!(amount, table.health_amount);
                        heals += 1;
                    }
                    Some(PickupKind::Ammo { magazines }) => {
                        assert_eq!(magazines, table.ammo_magazines);
                        ammo += 1;
                    }
                    None => none += 1,
                }
            }
            assert_eq!(heals + ammo + none, rolls);
            let freq = |n: u32| n as f32 / rolls as f32;
            assert!(
                (freq(heals) - table.health_chance).abs() < 0.015,
                "{kind} : soins {} vs attendu {}",
                freq(heals),
                table.health_chance
            );
            assert!(
                (freq(ammo) - table.ammo_chance).abs() < 0.015,
                "{kind} : munitions {} vs attendu {}",
                freq(ammo),
                table.ammo_chance
            );
            assert!(
                (freq(none) - (1.0 - table.drop_chance())).abs() < 0.015,
                "{kind} : rien {} vs attendu {}",
                freq(none),
                1.0 - table.drop_chance()
            );
        }
    }

    #[test]
    fn roll_drop_is_deterministic() {
        let mut a = Rng::new(2026);
        let mut b = Rng::new(2026);
        for _ in 0..200 {
            assert_eq!(
                roll_drop(EnemyKind::Brute, &mut a),
                roll_drop(EnemyKind::Brute, &mut b)
            );
        }
    }

    #[test]
    fn pickup_expires_after_its_lifetime() {
        let mut pickup = Pickup::new(
            PickupKind::Health { amount: 15.0 },
            Vec3::new(1.0, 0.0, 2.0),
        );
        assert_eq!(pickup.time_left(), PICKUP_LIFETIME_SECS);
        assert!(!pickup.tick(PICKUP_LIFETIME_SECS - 1.0));
        assert!((pickup.time_left() - 1.0).abs() < 1e-4);

        // Un pas négatif ne prolonge pas la durée de vie.
        assert!(!pickup.tick(-5.0));
        assert!((pickup.time_left() - 1.0).abs() < 1e-4);

        assert!(pickup.tick(2.0), "expire après la durée de vie");
        assert!(pickup.is_expired());
        assert_eq!(pickup.time_left(), 0.0);
        assert!(pickup.tick(0.1), "reste expiré");
    }

    #[test]
    fn pickup_reach_uses_horizontal_distance_only() {
        let pickup = Pickup::new(PickupKind::Ammo { magazines: 1 }, Vec3::new(4.0, 0.0, -2.0));
        assert_eq!(pickup.position(), Vec3::new(4.0, 0.0, -2.0));
        assert!(pickup.is_in_reach(Vec3::new(4.0, 0.0, -2.0)));
        assert!(
            pickup.is_in_reach(Vec3::new(4.0, 1.3, -2.0)),
            "sauter au-dessus de l'objet le ramasse"
        );
        assert!(pickup.is_in_reach(Vec3::new(4.0 + PICKUP_COLLECT_RADIUS - 0.01, 0.0, -2.0)));
        assert!(!pickup.is_in_reach(Vec3::new(4.0 + PICKUP_COLLECT_RADIUS + 0.01, 0.0, -2.0)));
        assert!(
            !pickup.is_in_reach(Vec3::new(5.0, 0.0, -1.0)),
            "diagonale de 1,41 m : hors portée"
        );
    }

    #[test]
    fn too_far_changes_nothing() {
        let spec = rifle();
        let mut state = WeaponState::new(&spec);
        drain_reserve(&mut state, &spec, 10);
        let reserve_before = state.reserve();
        let mut health = Health::new(100.0);
        health.apply_damage(30.0);

        let ammo = Pickup::new(PickupKind::Ammo { magazines: 1 }, Vec3::ZERO);
        let outcome = try_collect(
            &ammo,
            Vec3::new(3.0, 0.0, 0.0),
            &mut health,
            &mut state,
            &spec,
        );
        assert_eq!(outcome, CollectOutcome::TooFar);
        assert_eq!(state.reserve(), reserve_before);
        assert_eq!(health.current(), 70.0);

        let medkit = Pickup::new(PickupKind::Health { amount: 15.0 }, Vec3::ZERO);
        let outcome = try_collect(
            &medkit,
            Vec3::new(0.0, 0.0, 3.0),
            &mut health,
            &mut state,
            &spec,
        );
        assert_eq!(outcome, CollectOutcome::TooFar);
        assert_eq!(health.current(), 70.0);
    }

    #[test]
    fn ammo_pickup_adds_magazines_to_the_equipped_weapon() {
        // Fusil : chargeur 30, réserve max 150.
        let spec = rifle();
        let mut state = WeaponState::new(&spec);
        drain_reserve(&mut state, &spec, 40);
        assert_eq!(state.reserve(), 110);
        assert_eq!(state.magazine(), 30);

        let mut health = Health::new(100.0);
        let pickup = Pickup::new(PickupKind::Ammo { magazines: 1 }, Vec3::ZERO);

        // +30 munitions : la réserve monte de 110 à 140.
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::Collected(CollectedGain::Ammo(30))
        );
        assert_eq!(state.reserve(), 140);

        // +30 borné à 150 : seules 10 munitions sont ajoutées.
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::Collected(CollectedGain::Ammo(10))
        );
        assert_eq!(state.reserve(), 150);

        // Réserve pleine : sans effet, l'objet reste au sol.
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::NoEffect
        );
        assert_eq!(state.reserve(), 150);
        assert_eq!(state.magazine(), 30, "le chargeur n'est pas touché");
        assert_eq!(health.current(), 100.0, "les munitions ne soignent pas");

        // Colosse (2 chargeurs) sur le pistolet : 2 × 12 = 24.
        let pistol = builtin_spec(WeaponId::Pistol);
        let mut state = WeaponState::new(&pistol);
        drain_reserve(&mut state, &pistol, 30);
        assert_eq!(state.reserve(), 30);
        let pickup = Pickup::new(PickupKind::Ammo { magazines: 2 }, Vec3::ZERO);
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &pistol),
            CollectOutcome::Collected(CollectedGain::Ammo(24))
        );
        assert_eq!(state.reserve(), 54);
    }

    #[test]
    fn health_pickup_heals_and_is_clamped() {
        let spec = rifle();
        let mut state = WeaponState::new(&spec);
        let reserve_before = state.reserve();
        let mut health = Health::new(100.0);
        health.apply_damage(70.0); // 30 PV

        let pickup = Pickup::new(PickupKind::Health { amount: 15.0 }, Vec3::ZERO);
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::Collected(CollectedGain::Health(15.0))
        );
        assert_eq!(health.current(), 45.0);

        // Soin du Colosse (25 PV) : 45 - 20 = 25 PV, puis +25 = 50 PV.
        let big = Pickup::new(PickupKind::Health { amount: 25.0 }, Vec3::ZERO);
        health.apply_damage(20.0);
        assert_eq!(health.current(), 25.0);
        assert_eq!(
            try_collect(&big, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::Collected(CollectedGain::Health(25.0))
        );
        assert_eq!(health.current(), 50.0);

        // Soin borné : 96 + 15 → 100, gain réel 4.
        health.reset();
        health.apply_damage(4.0);
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::Collected(CollectedGain::Health(4.0))
        );
        assert_eq!(health.current(), 100.0);

        // Vie pleine : sans effet.
        assert_eq!(
            try_collect(&pickup, Vec3::ZERO, &mut health, &mut state, &spec),
            CollectOutcome::NoEffect
        );
        assert_eq!(health.current(), 100.0);
        assert_eq!(
            state.reserve(),
            reserve_before,
            "les soins ne donnent pas de munitions"
        );
    }
}
