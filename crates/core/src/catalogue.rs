//! Catalogue de secours : les 4 armes de base avec leurs caractéristiques.
//!
//! En jeu, les vraies valeurs viennent de `Assets/game/data/weapons/*.weapon.ron`.
//! Ces définitions servent de repli si un fichier manque ou est invalide, et de
//! référence pour les tests.

use crate::weapon::{FireMode, WeaponId, WeaponSpec};

/// Caractéristiques par défaut du pistolet.
pub fn pistol() -> WeaponSpec {
    WeaponSpec {
        id: WeaponId::Pistol,
        name: "P-12 Sidearm".to_string(),
        magazine_size: 12,
        reserve_max: 60,
        damage: 26.0,
        pellets: 1,
        rpm: 360.0,
        reload_secs: 1.5,
        spread_deg: 0.9,
        ads_spread_mult: 0.5,
        recoil_pitch_deg: 2.2,
        range_m: 40.0,
        falloff_start_m: 18.0,
        fire_mode: FireMode::Semi,
        move_speed_mult: 1.0,
    }
}

/// Caractéristiques par défaut du fusil d'assaut.
pub fn rifle() -> WeaponSpec {
    WeaponSpec {
        id: WeaponId::Rifle,
        name: "AR-7 Vanguard".to_string(),
        magazine_size: 30,
        reserve_max: 150,
        damage: 24.0,
        pellets: 1,
        rpm: 600.0,
        reload_secs: 3.3,
        spread_deg: 0.7,
        ads_spread_mult: 0.35,
        recoil_pitch_deg: 1.3,
        range_m: 70.0,
        falloff_start_m: 35.0,
        fire_mode: FireMode::Auto,
        move_speed_mult: 0.92,
    }
}

/// Caractéristiques par défaut du pistolet-mitrailleur.
pub fn smg() -> WeaponSpec {
    WeaponSpec {
        id: WeaponId::Smg,
        name: "K-9 Wasp".to_string(),
        magazine_size: 32,
        reserve_max: 160,
        damage: 15.0,
        pellets: 1,
        rpm: 850.0,
        reload_secs: 2.75,
        spread_deg: 1.6,
        ads_spread_mult: 0.6,
        recoil_pitch_deg: 0.9,
        range_m: 30.0,
        falloff_start_m: 12.0,
        fire_mode: FireMode::Auto,
        move_speed_mult: 0.97,
    }
}

/// Caractéristiques par défaut du fusil à pompe.
pub fn shotgun() -> WeaponSpec {
    WeaponSpec {
        id: WeaponId::Shotgun,
        name: "M-4 Breaker".to_string(),
        magazine_size: 6,
        reserve_max: 30,
        damage: 9.0,
        pellets: 8,
        rpm: 75.0,
        reload_secs: 3.2,
        spread_deg: 4.0,
        ads_spread_mult: 0.8,
        recoil_pitch_deg: 5.0,
        range_m: 18.0,
        falloff_start_m: 6.0,
        fire_mode: FireMode::Semi,
        move_speed_mult: 0.9,
    }
}

/// Les 4 armes dans l'ordre canonique des emplacements.
pub fn builtin_specs() -> [WeaponSpec; 4] {
    [pistol(), rifle(), smg(), shotgun()]
}

/// Caractéristiques par défaut d'une arme donnée.
pub fn builtin_spec(id: WeaponId) -> WeaponSpec {
    match id {
        WeaponId::Pistol => pistol(),
        WeaponId::Rifle => rifle(),
        WeaponId::Smg => smg(),
        WeaponId::Shotgun => shotgun(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_order_matches_slots() {
        for (index, spec) in builtin_specs().iter().enumerate() {
            assert_eq!(spec.id.slot(), index);
            assert_eq!(WeaponId::ALL[index], spec.id);
        }
    }

    #[test]
    fn specs_are_internally_coherent() {
        for spec in builtin_specs() {
            assert!(spec.magazine_size > 0, "{}", spec.id);
            assert!(spec.reserve_max >= spec.magazine_size, "{}", spec.id);
            assert!(spec.damage > 0.0, "{}", spec.id);
            assert!(spec.pellets >= 1, "{}", spec.id);
            assert!(spec.rpm > 0.0, "{}", spec.id);
            assert!(spec.reload_secs > 0.0, "{}", spec.id);
            assert!(spec.range_m > spec.falloff_start_m, "{}", spec.id);
            assert!(
                spec.ads_spread_mult > 0.0 && spec.ads_spread_mult <= 1.0,
                "{}",
                spec.id
            );
            assert!(
                spec.move_speed_mult > 0.0 && spec.move_speed_mult <= 1.0,
                "{}",
                spec.id
            );
        }
    }

    #[test]
    fn data_names_round_trip() {
        for id in WeaponId::ALL {
            assert_eq!(WeaponId::from_data_name(id.as_str()), Some(id));
        }
        assert_eq!(WeaponId::from_data_name("railgun"), None);
    }

    #[test]
    fn ron_data_files_match_builtin_fallback() {
        // Les fichiers de données sont la source de vérité en jeu ; le repli
        // intégré doit rester strictement identique pour éviter les surprises.
        let files: [(&str, WeaponId, &str); 4] = [
            (
                "pistol.weapon.ron",
                WeaponId::Pistol,
                include_str!("../../../Assets/game/data/weapons/pistol.weapon.ron"),
            ),
            (
                "rifle.weapon.ron",
                WeaponId::Rifle,
                include_str!("../../../Assets/game/data/weapons/rifle.weapon.ron"),
            ),
            (
                "smg.weapon.ron",
                WeaponId::Smg,
                include_str!("../../../Assets/game/data/weapons/smg.weapon.ron"),
            ),
            (
                "shotgun.weapon.ron",
                WeaponId::Shotgun,
                include_str!("../../../Assets/game/data/weapons/shotgun.weapon.ron"),
            ),
        ];

        for (name, id, source) in files {
            let parsed: WeaponSpec =
                ron::from_str(source).unwrap_or_else(|error| panic!("{name} invalide : {error}"));
            assert_eq!(parsed, builtin_spec(id), "{name} diverge du repli intégré");
        }
    }
}
