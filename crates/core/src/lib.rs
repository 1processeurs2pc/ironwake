//! Règles de jeu pures d'IRONWAKE.
//!
//! Cette crate ne dépend ni de Bevy, ni du rendu, ni du système de fichiers.
//! Elle contient la simulation logique (santé, armes, déplacement, collisions,
//! niveau blockout) afin d'être testable rapidement et réutilisable côté serveur
//! ou dans un outil hors-ligne.

pub mod arsenal;
pub mod catalogue;
pub mod collision;
pub mod enemy;
pub mod health;
pub mod level;
pub mod movement;
pub mod nav;
pub mod pickups;
pub mod rng;
pub mod waves;
pub mod weapon;

pub use catalogue::{builtin_spec, builtin_specs};
pub use enemy::{
    EnemyActivity, EnemyBrain, EnemyIntent, EnemyKind, EnemySpec, builtin_enemy_spec,
    builtin_enemy_specs,
};
pub use nav::NavGrid;
pub use pickups::{
    CollectOutcome, CollectedGain, DropTable, Pickup, PickupKind, drop_table, roll_drop,
    try_collect,
};
pub use waves::{WaveConfig, WaveDirector, WaveEvent, WavePhase};
pub use weapon::{
    FireMode, TriggerState, WeaponEvent, WeaponId, WeaponPhase, WeaponSpec, WeaponState,
};

/// Version de la crate (issue de `Cargo.toml`).
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
