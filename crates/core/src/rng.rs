//! Générateur pseudo-aléatoire déterministe (xorshift64*), sans dépendance externe.
//!
//! La simulation l'utilise pour la dispersion des tirs et le recul. Une graine
//! fixe donne toujours la même séquence : les tests et les replays sont stables.

/// Petit générateur reproductible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Crée un générateur. La graine `0` est remplacée par une valeur non nulle.
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// Prochain entier 32 bits.
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    /// Flottant dans `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Flottant dans `[min, max)`.
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }

    /// Point uniforme dans le disque unité (échantillonnage polaire).
    pub fn unit_disc(&mut self) -> (f32, f32) {
        let radius = self.next_f32().sqrt();
        let angle = self.next_f32() * std::f32::consts::TAU;
        (radius * angle.cos(), radius * angle.sin())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn zero_seed_is_replaced() {
        let mut zero = Rng::new(0);
        let mut reference = Rng::new(0x9E37_79B9_7F4A_7C15);
        assert_eq!(zero.next_u32(), reference.next_u32());
    }

    #[test]
    fn floats_stay_in_unit_interval() {
        let mut rng = Rng::new(7);
        for _ in 0..10_000 {
            let value = rng.next_f32();
            assert!((0.0..1.0).contains(&value), "valeur hors bornes : {value}");
        }
    }

    #[test]
    fn disc_samples_stay_inside_unit_circle() {
        let mut rng = Rng::new(99);
        for _ in 0..5_000 {
            let (x, y) = rng.unit_disc();
            assert!(x * x + y * y <= 1.0 + 1e-5);
        }
    }
}
