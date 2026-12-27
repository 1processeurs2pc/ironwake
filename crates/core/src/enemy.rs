//! Ennemis côté règles : archétypes, caractéristiques et cerveau (machine à états).
//!
//! Le cerveau est une fonction pure de l'état courant : il reçoit la position de
//! l'ennemi, celle de la cible et la visibilité (ligne de vue calculée par
//! l'appelant), et retourne les intentions du pas (`Move`, `Attack`). Le rendu,
//! les déplacements physiques et les projectiles restent dans la crate `ironwake`.

use std::fmt;

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Rayon (m) dans lequel une cible poursuivie mais non vue est considérée atteinte.
const LAST_KNOWN_ARRIVAL_RADIUS: f32 = 0.35;
/// Marge (m) accordée à une attaque de mêlée au moment où la préparation se termine.
pub const MELEE_REACH_MARGIN: f32 = 0.35;

/// Archétype d'ennemi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyKind {
    /// Rôdeur : rapide, mêlée, peu de points de vie.
    Stalker,
    /// Tireur : lent, attaque à distance (projectile).
    Shooter,
    /// Colosse : lent et résistant, mêlée dévastatrice.
    Brute,
}

impl EnemyKind {
    /// Ordre canonique (utilisé par les tests et les tableaux de grilles).
    pub const ALL: [EnemyKind; 3] = [EnemyKind::Stalker, EnemyKind::Shooter, EnemyKind::Brute];

    /// Nom utilisé dans les données et les noms de fichiers.
    pub fn as_str(self) -> &'static str {
        match self {
            EnemyKind::Stalker => "stalker",
            EnemyKind::Shooter => "shooter",
            EnemyKind::Brute => "brute",
        }
    }
}

impl fmt::Display for EnemyKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Caractéristiques complètes d'un archétype d'ennemi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnemySpec {
    /// Archétype.
    pub kind: EnemyKind,
    /// Nom affiché (ASCII).
    pub name: String,
    /// Points de vie au maximum.
    pub max_health: f32,
    /// Vitesse de déplacement, en m/s.
    pub move_speed: f32,
    /// Dégâts d'une attaque (coup de mêlée ou projectile).
    pub damage: f32,
    /// Distance horizontale maximale pour déclencher une attaque (m).
    pub attack_range: f32,
    /// Temps de préparation avant que le coup ne parte (télégraphe), en secondes.
    pub attack_windup_secs: f32,
    /// Temps de récupération après le coup avant de pouvoir réattaquer, en secondes.
    pub attack_recover_secs: f32,
    /// Distance de détection de la cible (avec ligne de vue), en mètres.
    pub sight_range: f32,
    /// Demi-largeur de la boîte de collision, en mètres.
    pub radius: f32,
    /// Hauteur de la boîte de collision, en mètres.
    pub height: f32,
    /// Vrai si l'attaque est un projectile à distance, faux pour la mêlée.
    pub ranged: bool,
    /// Vitesse du projectile (m/s) ; 0 pour une attaque de mêlée.
    pub projectile_speed: f32,
    /// Coût en points de budget de vague.
    pub wave_cost: u32,
    /// Points de score accordés à l'élimination.
    pub score: u32,
}

impl EnemySpec {
    /// Durée d'un cycle complet d'attaque (préparation + récupération), en secondes.
    pub fn attack_cycle_secs(&self) -> f32 {
        self.attack_windup_secs + self.attack_recover_secs
    }

    /// Demi-taille de la boîte englobante (le centre est à `height / 2` au-dessus des pieds).
    pub fn half_extents(&self) -> Vec3 {
        Vec3::new(self.radius, self.height * 0.5, self.radius)
    }

    /// Dégâts infligés par seconde en attaque continue (indicatif d'équilibrage).
    pub fn damage_per_second(&self) -> f32 {
        let cycle = self.attack_cycle_secs();
        if cycle > 0.0 {
            self.damage / cycle
        } else {
            0.0
        }
    }
}

/// Caractéristiques par défaut du Rôdeur (mêlée rapide).
pub fn stalker() -> EnemySpec {
    EnemySpec {
        kind: EnemyKind::Stalker,
        name: "Rodeur".to_string(),
        max_health: 60.0,
        move_speed: 4.8,
        damage: 12.0,
        attack_range: 1.7,
        attack_windup_secs: 0.35,
        attack_recover_secs: 0.65,
        sight_range: 40.0,
        radius: 0.4,
        height: 1.8,
        ranged: false,
        projectile_speed: 0.0,
        wave_cost: 1,
        score: 10,
    }
}

/// Caractéristiques par défaut du Tireur (projectile à distance).
pub fn shooter() -> EnemySpec {
    EnemySpec {
        kind: EnemyKind::Shooter,
        name: "Tireur".to_string(),
        max_health: 45.0,
        move_speed: 2.7,
        damage: 9.0,
        attack_range: 15.0,
        attack_windup_secs: 0.55,
        attack_recover_secs: 1.2,
        sight_range: 40.0,
        radius: 0.4,
        height: 1.8,
        ranged: true,
        projectile_speed: 24.0,
        wave_cost: 2,
        score: 15,
    }
}

/// Caractéristiques par défaut du Colosse (mêlée lourde et résistante).
pub fn brute() -> EnemySpec {
    EnemySpec {
        kind: EnemyKind::Brute,
        name: "Colosse".to_string(),
        max_health: 260.0,
        move_speed: 2.0,
        damage: 28.0,
        attack_range: 2.3,
        attack_windup_secs: 0.75,
        attack_recover_secs: 1.25,
        sight_range: 40.0,
        radius: 0.65,
        height: 2.4,
        ranged: false,
        projectile_speed: 0.0,
        wave_cost: 4,
        score: 40,
    }
}

/// Les trois archétypes dans l'ordre de `EnemyKind::ALL`.
pub fn builtin_enemy_specs() -> [EnemySpec; 3] {
    [stalker(), shooter(), brute()]
}

/// Caractéristiques par défaut d'un archétype.
pub fn builtin_enemy_spec(kind: EnemyKind) -> EnemySpec {
    match kind {
        EnemyKind::Stalker => stalker(),
        EnemyKind::Shooter => shooter(),
        EnemyKind::Brute => brute(),
    }
}

/// Activité courante du cerveau.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyActivity {
    /// N'a pas encore vu la cible (ou a perdu sa trace).
    Idle,
    /// Se déplace vers la cible (ou vers sa dernière position connue).
    Chase,
    /// Prépare une attaque : immobile, le coup part à la fin du délai.
    Windup { remaining: f32 },
    /// Récupère après une attaque : immobile avant de pouvoir réattaquer.
    Recover { remaining: f32 },
    /// Mort : plus aucune intention.
    Dead,
}

/// Intention retournée par le cerveau pour un pas de simulation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyIntent {
    /// Avancer dans cette direction horizontale (normée) à `move_speed`.
    Move(Vec3),
    /// Déclencher l'attaque maintenant (coup de mêlée ou tir de projectile).
    Attack,
}

/// Cerveau déterministe d'un ennemi : perception simplifiée + machine à états.
#[derive(Debug, Clone, PartialEq)]
pub struct EnemyBrain {
    activity: EnemyActivity,
    last_known_target: Option<Vec3>,
}

impl Default for EnemyBrain {
    fn default() -> Self {
        Self::new()
    }
}

impl EnemyBrain {
    /// Cerveau au repos, sans cible connue.
    pub fn new() -> Self {
        Self {
            activity: EnemyActivity::Idle,
            last_known_target: None,
        }
    }

    pub fn activity(&self) -> EnemyActivity {
        self.activity
    }

    pub fn last_known_target(&self) -> Option<Vec3> {
        self.last_known_target
    }

    pub fn is_dead(&self) -> bool {
        self.activity == EnemyActivity::Dead
    }

    /// Passe le cerveau à l'état mort (idempotent).
    pub fn kill(&mut self) {
        self.activity = EnemyActivity::Dead;
        self.last_known_target = None;
    }

    /// Avance le cerveau d'un pas de durée `dt`.
    ///
    /// - `position` : pieds de l'ennemi.
    /// - `target` : position de la cible (le joueur).
    /// - `has_line_of_sight` : vrai si aucun décor ne bloque la vue en direction de la cible.
    ///
    /// Règles :
    /// - la cible est perçue si elle est à portée de vue et visible ;
    /// - en vue et à portée d'attaque ⇒ préparation (`Windup`) puis `Attack` si la cible
    ///   est toujours valide à la fin de la préparation (à portée pour la mêlée, visible
    ///   pour le tir), puis récupération (`Recover`) ;
    /// - sans vue : poursuite de la dernière position connue, puis retour au repos ;
    /// - mort : aucune intention.
    pub fn tick(
        &mut self,
        dt: f32,
        spec: &EnemySpec,
        position: Vec3,
        target: Vec3,
        has_line_of_sight: bool,
    ) -> Vec<EnemyIntent> {
        let mut intents = Vec::new();
        if self.activity == EnemyActivity::Dead {
            return intents;
        }
        let dt = dt.max(0.0);
        let to_target = horizontal(target - position);
        let distance = to_target.length();
        let sees = has_line_of_sight && distance <= spec.sight_range;
        if sees {
            self.last_known_target = Some(target);
        }

        match &mut self.activity {
            EnemyActivity::Dead => return intents,
            EnemyActivity::Windup { remaining } => {
                *remaining -= dt;
                if *remaining > 0.0 {
                    return intents;
                }
                let leftover = -*remaining;
                let hit_lands = if spec.ranged {
                    sees
                } else {
                    distance <= spec.attack_range + MELEE_REACH_MARGIN
                };
                if hit_lands {
                    intents.push(EnemyIntent::Attack);
                }
                self.activity = EnemyActivity::Recover {
                    remaining: (spec.attack_recover_secs - leftover).max(0.0),
                };
                return intents;
            }
            EnemyActivity::Recover { remaining } => {
                *remaining -= dt;
                if *remaining > 0.0 {
                    return intents;
                }
                // Récupération terminée : la décision est prise ci-dessous.
            }
            EnemyActivity::Idle | EnemyActivity::Chase => {}
        }

        if !sees {
            // Poursuite de la dernière position connue, puis repos.
            if let Some(last) = self.last_known_target {
                let to_last = horizontal(last - position);
                let last_distance = to_last.length();
                if last_distance > LAST_KNOWN_ARRIVAL_RADIUS {
                    self.activity = EnemyActivity::Chase;
                    intents.push(EnemyIntent::Move(to_last / last_distance));
                } else {
                    self.last_known_target = None;
                    self.activity = EnemyActivity::Idle;
                }
            } else {
                self.activity = EnemyActivity::Idle;
            }
            return intents;
        }

        if distance <= spec.attack_range {
            // La cible entre en portée : télégraphe avant le coup.
            self.activity = EnemyActivity::Windup {
                remaining: spec.attack_windup_secs,
            };
            return intents;
        }

        self.activity = EnemyActivity::Chase;
        if distance > 1e-4 {
            intents.push(EnemyIntent::Move(to_target / distance));
        }
        intents
    }
}

/// Vecteur horizontal (plan XZ) entre deux positions.
fn horizontal(delta: Vec3) -> Vec3 {
    Vec3::new(delta.x, 0.0, delta.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    const DT: f32 = 1.0 / 60.0;

    fn run(
        brain: &mut EnemyBrain,
        spec: &EnemySpec,
        position: Vec3,
        target: Vec3,
        los: bool,
        seconds: f32,
    ) -> Vec<EnemyIntent> {
        let mut intents = Vec::new();
        let steps = (seconds / DT).ceil() as usize;
        for _ in 0..steps {
            intents.extend(brain.tick(DT, spec, position, target, los));
        }
        intents
    }

    #[test]
    fn builtin_enemy_specs_are_coherent() {
        let specs = builtin_enemy_specs();
        for (index, spec) in specs.iter().enumerate() {
            assert_eq!(spec.kind, EnemyKind::ALL[index]);
            assert_eq!(spec.kind, builtin_enemy_spec(spec.kind).kind);
            assert!(!spec.name.is_empty(), "{}", spec.kind);
            assert!(spec.name.is_ascii(), "{}", spec.kind);
            assert!(spec.max_health > 0.0, "{}", spec.kind);
            assert!(spec.move_speed > 0.0, "{}", spec.kind);
            assert!(spec.damage > 0.0, "{}", spec.kind);
            assert!(spec.attack_range > 0.0, "{}", spec.kind);
            assert!(spec.attack_windup_secs > 0.0, "{}", spec.kind);
            assert!(spec.attack_recover_secs > 0.0, "{}", spec.kind);
            assert!(spec.sight_range >= spec.attack_range, "{}", spec.kind);
            assert!(spec.radius > 0.0 && spec.radius < 1.5, "{}", spec.kind);
            assert!(spec.height > 1.0 && spec.height < 4.0, "{}", spec.kind);
            assert!(spec.wave_cost >= 1, "{}", spec.kind);
            assert!(spec.score > 0, "{}", spec.kind);
            if spec.ranged {
                assert!(spec.projectile_speed > 0.0, "{}", spec.kind);
            } else {
                assert_eq!(spec.projectile_speed, 0.0, "{}", spec.kind);
            }
        }
    }

    #[test]
    fn stalker_is_the_cheapest_and_brute_the_toughest() {
        let specs = builtin_enemy_specs();
        let cheapest = specs.iter().map(|s| s.wave_cost).min().unwrap();
        let priciest = specs.iter().map(|s| s.wave_cost).max().unwrap();
        assert_eq!(stalker().wave_cost, cheapest);
        assert_eq!(brute().wave_cost, priciest);
        assert!(brute().max_health > stalker().max_health);
        assert!(brute().max_health > shooter().max_health);
        assert!(stalker().move_speed > shooter().move_speed);
    }

    #[test]
    fn idle_enemy_stays_idle_without_line_of_sight() {
        let spec = stalker();
        let mut brain = EnemyBrain::new();
        let intents = run(
            &mut brain,
            &spec,
            Vec3::ZERO,
            vec3(0.0, 0.0, -10.0),
            false,
            1.0,
        );
        assert!(intents.is_empty());
        assert_eq!(brain.activity(), EnemyActivity::Idle);
        assert!(brain.last_known_target().is_none());
    }

    #[test]
    fn enemy_chases_then_attacks_after_windup_and_recovers() {
        let spec = stalker();
        let mut brain = EnemyBrain::new();
        let position = Vec3::ZERO;
        let far_target = vec3(0.0, 0.0, -6.0);

        let intents = brain.tick(DT, &spec, position, far_target, true);
        assert_eq!(brain.activity(), EnemyActivity::Chase);
        assert_eq!(intents.len(), 1);
        match intents[0] {
            EnemyIntent::Move(dir) => {
                assert!((dir.length() - 1.0).abs() < 1e-4);
                assert!((dir - vec3(0.0, 0.0, -1.0)).length() < 1e-4);
            }
            other => panic!("intention inattendue : {other:?}"),
        }

        // À portée : préparation, aucun mouvement.
        let near_target = vec3(0.0, 0.0, -1.0);
        let intents = brain.tick(DT, &spec, position, near_target, true);
        assert!(intents.is_empty());
        assert!(matches!(brain.activity(), EnemyActivity::Windup { .. }));

        // Toujours en préparation : rien ne part.
        let intents = run(
            &mut brain,
            &spec,
            position,
            near_target,
            true,
            spec.attack_windup_secs * 0.5,
        );
        assert!(intents.is_empty());

        // Fin de la préparation : le coup part une seule fois.
        let mut attacks = 0;
        let mut moves = 0;
        let mut recovery_seen = false;
        for _ in 0..40 {
            for intent in brain.tick(DT, &spec, position, near_target, true) {
                match intent {
                    EnemyIntent::Attack => attacks += 1,
                    EnemyIntent::Move(_) => moves += 1,
                }
            }
            if matches!(brain.activity(), EnemyActivity::Recover { .. }) {
                recovery_seen = true;
            }
            if attacks > 0 {
                break;
            }
        }
        assert_eq!(attacks, 1, "un seul coup par cycle");
        assert_eq!(moves, 0, "aucun mouvement pendant la préparation");
        assert!(recovery_seen);

        // Pendant la récupération : aucune intention.
        let intents = run(
            &mut brain,
            &spec,
            position,
            near_target,
            true,
            spec.attack_recover_secs * 0.5,
        );
        assert!(intents.is_empty());

        // Après récupération, la cible est toujours à portée : nouveau cycle.
        let mut windup_again = false;
        for _ in 0..80 {
            brain.tick(DT, &spec, position, near_target, true);
            if matches!(brain.activity(), EnemyActivity::Windup { .. }) {
                windup_again = true;
                break;
            }
        }
        assert!(windup_again, "le cycle d'attaque doit recommencer");
    }

    #[test]
    fn melee_attack_is_cancelled_when_target_leaves_range() {
        let spec = stalker();
        let mut brain = EnemyBrain::new();
        let position = Vec3::ZERO;
        let near = vec3(0.0, 0.0, -1.0);
        brain.tick(DT, &spec, position, near, true);
        assert!(matches!(brain.activity(), EnemyActivity::Windup { .. }));

        // La cible s'éloigne pendant la préparation.
        let escaped = vec3(0.0, 0.0, -8.0);
        let intents = run(
            &mut brain,
            &spec,
            position,
            escaped,
            true,
            spec.attack_windup_secs + 0.05,
        );
        assert!(
            !intents.iter().any(|i| *i == EnemyIntent::Attack),
            "le coup de mêlée ne doit pas toucher une cible sortie de portée"
        );
        assert!(matches!(brain.activity(), EnemyActivity::Recover { .. }));
    }

    #[test]
    fn ranged_attack_needs_line_of_sight_when_windup_ends() {
        let spec = shooter();
        let mut brain = EnemyBrain::new();
        let position = Vec3::ZERO;
        let target = vec3(0.0, 0.0, -10.0);
        brain.tick(DT, &spec, position, target, true);
        assert!(matches!(brain.activity(), EnemyActivity::Windup { .. }));

        // Un mur s'interpose : le tir est annulé.
        let intents = run(
            &mut brain,
            &spec,
            position,
            target,
            false,
            spec.attack_windup_secs + 0.1,
        );
        assert!(!intents.iter().any(|i| *i == EnemyIntent::Attack));
        assert!(matches!(brain.activity(), EnemyActivity::Recover { .. }));

        // Cible visible, mais hors de portée (20 m > 15 m) : le tireur avance.
        let mut brain = EnemyBrain::new();
        let intents = brain.tick(DT, &spec, position, vec3(0.0, 0.0, -20.0), true);
        assert!(matches!(brain.activity(), EnemyActivity::Chase));
        assert!(matches!(intents.as_slice(), [EnemyIntent::Move(_)]));
    }

    #[test]
    fn loses_sight_and_walks_to_last_known_position_then_rests() {
        let spec = stalker();
        let mut brain = EnemyBrain::new();
        let position = Vec3::ZERO;
        let target = vec3(0.0, 0.0, -5.0);
        brain.tick(DT, &spec, position, target, true);
        assert_eq!(brain.activity(), EnemyActivity::Chase);
        assert_eq!(brain.last_known_target(), Some(target));

        // La cible disparaît derrière un mur : cap sur la dernière position connue.
        let mut intents = brain.tick(DT, &spec, position, vec3(30.0, 0.0, 30.0), false);
        match intents.pop() {
            Some(EnemyIntent::Move(dir)) => {
                assert!((dir - vec3(0.0, 0.0, -1.0)).length() < 1e-4);
            }
            other => panic!("intention inattendue : {other:?}"),
        }
        assert_eq!(brain.activity(), EnemyActivity::Chase);
        assert_eq!(
            brain.last_known_target(),
            Some(target),
            "la dernière position connue ne doit pas être écrasée sans ligne de vue"
        );

        // Arrivé sur place sans rien voir : retour au repos.
        let intents = brain.tick(DT, &spec, target, vec3(30.0, 0.0, 30.0), false);
        assert!(intents.is_empty());
        assert_eq!(brain.activity(), EnemyActivity::Idle);
        assert!(brain.last_known_target().is_none());
    }

    #[test]
    fn target_out_of_sight_range_is_not_perceived() {
        let mut spec = stalker();
        spec.sight_range = 10.0;
        let mut brain = EnemyBrain::new();
        let intents = brain.tick(DT, &spec, Vec3::ZERO, vec3(0.0, 0.0, -25.0), true);
        assert!(intents.is_empty());
        assert_eq!(brain.activity(), EnemyActivity::Idle);
    }

    #[test]
    fn dead_brain_produces_nothing() {
        let spec = brute();
        let mut brain = EnemyBrain::new();
        brain.kill();
        assert!(brain.is_dead());
        let intents = run(
            &mut brain,
            &spec,
            Vec3::ZERO,
            vec3(0.0, 0.0, -1.0),
            true,
            2.0,
        );
        assert!(intents.is_empty());
        brain.kill();
        assert!(brain.is_dead());
    }

    #[test]
    fn longer_windup_means_lower_damage_per_second_for_same_damage() {
        let mut a = stalker();
        let mut b = stalker();
        b.attack_recover_secs *= 2.0;
        let _ = &mut a;
        assert!(a.damage_per_second() > b.damage_per_second());
    }
}
