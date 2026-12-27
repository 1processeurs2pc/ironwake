//! Volumes de collision simples (boîtes alignées sur les axes) et lancers de rayon.

use glam::Vec3;

/// Point d'impact d'un rayon sur une `Aabb`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// Distance le long du rayon (dans `[0, max_dist]`).
    pub distance: f32,
    /// Normale de la face touchée. Nulle si l'origine du rayon est à l'intérieur.
    pub normal: Vec3,
}

/// Boîte englobante alignée sur les axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// Construit une boîte à partir de deux coins opposés (dans n'importe quel ordre).
    pub fn new(a: Vec3, b: Vec3) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    pub fn from_center_half_extents(center: Vec3, half_extents: Vec3) -> Self {
        let half = half_extents.abs();
        Self {
            min: center - half,
            max: center + half,
        }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    /// Agrandit (ou rétrécit) la boîte de `amount` sur chaque face.
    pub fn expanded(&self, amount: f32) -> Self {
        Self {
            min: self.min - Vec3::splat(amount),
            max: self.max + Vec3::splat(amount),
        }
    }

    /// Vrai si les deux boîtes se chevauchent avec un volume strictement positif.
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
            && self.min.z < other.max.z
            && self.max.z > other.min.z
    }

    pub fn contains_point(&self, point: Vec3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// Test rayon/boîte (méthode des dalles).
    ///
    /// Retourne le premier impact dans `[0, max_dist]`. Si l'origine est déjà
    /// dans la boîte, la distance vaut `0.0` et la normale est nulle.
    /// Un rayon de direction nulle ne touche que si l'origine est dans la boîte.
    pub fn ray_hit(&self, origin: Vec3, direction: Vec3, max_dist: f32) -> Option<RayHit> {
        if max_dist < 0.0 {
            return None;
        }
        let mut t_min = 0.0_f32;
        let mut t_max = max_dist;
        let mut normal = Vec3::ZERO;

        for axis in 0..3 {
            let o = origin[axis];
            let d = direction[axis];
            if d.abs() < 1e-8 {
                if o < self.min[axis] || o > self.max[axis] {
                    return None;
                }
                continue;
            }
            let inv = 1.0 / d;
            let mut t1 = (self.min[axis] - o) * inv;
            let mut t2 = (self.max[axis] - o) * inv;
            let mut axis_normal = -1.0_f32;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                axis_normal = 1.0;
            }
            if t1 > t_min {
                t_min = t1;
                normal = Vec3::ZERO;
                normal[axis] = axis_normal;
            }
            if t2 < t_max {
                t_max = t2;
            }
            if t_min > t_max {
                return None;
            }
        }

        Some(RayHit {
            distance: t_min,
            normal,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn unit_box() -> Aabb {
        Aabb::from_center_half_extents(Vec3::ZERO, Vec3::splat(1.0))
    }

    #[test]
    fn new_normalizes_corner_order() {
        let a = Aabb::new(vec3(2.0, 1.0, 0.0), vec3(-1.0, 3.0, 5.0));
        assert_eq!(a.min, vec3(-1.0, 1.0, 0.0));
        assert_eq!(a.max, vec3(2.0, 3.0, 5.0));
    }

    #[test]
    fn intersection_requires_positive_volume() {
        let a = unit_box();
        let touching = Aabb::from_center_half_extents(vec3(2.0, 0.0, 0.0), Vec3::splat(1.0));
        assert!(!a.intersects(&touching));
        let overlapping = Aabb::from_center_half_extents(vec3(1.5, 0.0, 0.0), Vec3::splat(1.0));
        assert!(a.intersects(&overlapping));
    }

    #[test]
    fn ray_hits_the_nearest_face() {
        let hit = unit_box()
            .ray_hit(vec3(-5.0, 0.0, 0.0), Vec3::X, 10.0)
            .expect("le rayon doit toucher la boîte");
        assert!((hit.distance - 4.0).abs() < 1e-5);
        assert_eq!(hit.normal, vec3(-1.0, 0.0, 0.0));

        let hit = unit_box()
            .ray_hit(vec3(5.0, 0.0, 0.0), -Vec3::X, 10.0)
            .expect("le rayon doit toucher la boîte");
        assert!((hit.distance - 4.0).abs() < 1e-5);
        assert_eq!(hit.normal, vec3(1.0, 0.0, 0.0));
    }

    #[test]
    fn ray_respects_max_distance() {
        let origin = vec3(-5.0, 0.0, 0.0);
        assert!(unit_box().ray_hit(origin, Vec3::X, 3.9).is_none());
        assert!(unit_box().ray_hit(origin, Vec3::X, 4.1).is_some());
    }

    #[test]
    fn ray_parallel_misses_when_outside_slab() {
        let origin = vec3(-5.0, 2.0, 0.0);
        assert!(unit_box().ray_hit(origin, Vec3::X, 100.0).is_none());
        let origin = vec3(-5.0, 0.0, 0.0);
        assert!(unit_box().ray_hit(origin, Vec3::Y, 100.0).is_none());
    }

    #[test]
    fn ray_from_inside_reports_zero_distance() {
        let hit = unit_box()
            .ray_hit(Vec3::ZERO, Vec3::X, 10.0)
            .expect("l'origine est dans la boîte");
        assert_eq!(hit.distance, 0.0);
        assert_eq!(hit.normal, Vec3::ZERO);
    }

    #[test]
    fn diagonal_ray_hits_a_vertical_face() {
        let dir = vec3(1.0, 0.2, 0.0).normalize();
        let hit = unit_box()
            .ray_hit(vec3(-5.0, 0.0, 0.0), dir, 100.0)
            .expect("le rayon doit toucher la face -X");
        assert_eq!(hit.normal, vec3(-1.0, 0.0, 0.0));
        assert!(hit.distance > 3.5 && hit.distance < 4.5);
    }
}
