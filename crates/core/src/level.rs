//! Niveau blockout : source de vérité unique pour le visuel et la collision.
//!
//! L'arène est un bloc de 30 × 30 mètres entouré de murs de 5 mètres, avec des
//! piliers et des caisses qui servent de couvert. Le rendu (crate `ironwake`)
//! instancie un `Cuboid` par `Block` ; la simulation utilise les mêmes blocs
//! convertis en `Aabb`.

use glam::{Vec3, vec3};

use crate::collision::Aabb;

/// Demi-taille intérieure de l'arène, en mètres (murs intérieurs à ±15 m).
pub const ARENA_HALF_EXTENT: f32 = 15.0;
/// Hauteur des murs, en mètres.
pub const WALL_HEIGHT: f32 = 5.0;

/// Rôle visuel et gameplay d'un bloc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// Sol (dessus à y = 0).
    Floor,
    /// Mur de périmètre.
    Wall,
    /// Pilier haut.
    Pillar,
    /// Caisse / couvert bas.
    Crate,
}

/// Bloc blockout : une boîte centrée, alignée sur les axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub center: Vec3,
    pub half_extents: Vec3,
    pub kind: BlockKind,
}

impl Block {
    pub fn aabb(&self) -> Aabb {
        Aabb::from_center_half_extents(self.center, self.half_extents)
    }
}

/// Description complète de l'arène.
#[derive(Debug, Clone, PartialEq)]
pub struct Arena {
    pub blocks: Vec<Block>,
    /// Position des pieds du joueur au démarrage.
    pub spawn: Vec3,
    /// Lacet initial du joueur, en radians (0 = regarde vers -Z).
    pub spawn_yaw: f32,
}

impl Arena {
    /// Colliders statiques pour le contrôleur de déplacement et les tirs.
    pub fn colliders(&self) -> Vec<Aabb> {
        self.blocks.iter().map(Block::aabb).collect()
    }

    /// Altitude du dessus du bloc le plus haut contenant `(x, z)`.
    pub fn top_surface_at(&self, x: f32, z: f32) -> Option<f32> {
        self.blocks
            .iter()
            .filter(|block| {
                x >= block.center.x - block.half_extents.x
                    && x <= block.center.x + block.half_extents.x
                    && z >= block.center.z - block.half_extents.z
                    && z <= block.center.z + block.half_extents.z
            })
            .map(|block| block.center.y + block.half_extents.y)
            .fold(None, |best: Option<f32>, top| {
                Some(best.map_or(top, |b| b.max(top)))
            })
    }

    /// Vrai si un point est à l'intérieur d'au moins un bloc.
    pub fn point_inside_any_block(&self, point: Vec3) -> bool {
        self.blocks
            .iter()
            .any(|block| block.aabb().contains_point(point))
    }
}

/// Positions au sol des cibles d'entraînement (pieds au centre).
pub fn target_positions() -> [Vec3; 3] {
    [
        vec3(-7.0, 0.0, -10.0),
        vec3(0.0, 0.0, -11.0),
        vec3(7.0, 0.0, -10.0),
    ]
}

/// Construit l'arène blockout de départ (« Hangar 01 »).
///
/// Dimensions utiles : sol de 30 × 30 m (dessus à y = 0), murs de 5 m
/// d'épaisseur 1 m, piliers de 4 m, caisses de 1,2 à 2 m.
pub fn blockout_arena() -> Arena {
    let mut blocks = Vec::new();

    // Sol : 30 × 30 × 0,5 m, dessus à y = 0.
    blocks.push(Block {
        center: vec3(0.0, -0.25, 0.0),
        half_extents: vec3(ARENA_HALF_EXTENT, 0.25, ARENA_HALF_EXTENT),
        kind: BlockKind::Floor,
    });

    // Murs de périmètre (face intérieure à ±15 m, hauteur 5 m).
    let half_wall = WALL_HEIGHT * 0.5;
    let wall_offset = ARENA_HALF_EXTENT + 0.5;
    blocks.push(Block {
        center: vec3(0.0, half_wall, -wall_offset),
        half_extents: vec3(ARENA_HALF_EXTENT + 1.0, half_wall, 0.5),
        kind: BlockKind::Wall,
    });
    blocks.push(Block {
        center: vec3(0.0, half_wall, wall_offset),
        half_extents: vec3(ARENA_HALF_EXTENT + 1.0, half_wall, 0.5),
        kind: BlockKind::Wall,
    });
    blocks.push(Block {
        center: vec3(-wall_offset, half_wall, 0.0),
        half_extents: vec3(0.5, half_wall, ARENA_HALF_EXTENT + 1.0),
        kind: BlockKind::Wall,
    });
    blocks.push(Block {
        center: vec3(wall_offset, half_wall, 0.0),
        half_extents: vec3(0.5, half_wall, ARENA_HALF_EXTENT + 1.0),
        kind: BlockKind::Wall,
    });

    // Deux piliers hauts de 4 m dans la moitié nord.
    for x in [-5.0, 5.0] {
        blocks.push(Block {
            center: vec3(x, 2.0, -5.0),
            half_extents: vec3(0.5, 2.0, 0.5),
            kind: BlockKind::Pillar,
        });
    }

    // Couvert central bas (2 × 1,2 × 1 m).
    blocks.push(Block {
        center: vec3(0.0, 0.6, 0.0),
        half_extents: vec3(1.0, 0.6, 0.5),
        kind: BlockKind::Crate,
    });

    // Caisses latérales (3 × 1,5 × 2 m).
    for x in [-9.0, 9.0] {
        blocks.push(Block {
            center: vec3(x, 0.75, 4.0),
            half_extents: vec3(1.5, 0.75, 1.0),
            kind: BlockKind::Crate,
        });
    }

    // Caisses arrière, de part et d'autre du point d'apparition (2 × 2 × 1 m).
    for x in [-6.0, 6.0] {
        blocks.push(Block {
            center: vec3(x, 1.0, 9.0),
            half_extents: vec3(1.0, 1.0, 0.5),
            kind: BlockKind::Crate,
        });
    }

    Arena {
        blocks,
        spawn: vec3(0.0, 0.0, 10.0),
        spawn_yaw: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::{MoveConfig, MoveState, player_aabb};

    #[test]
    fn arena_has_floor_walls_and_cover() {
        let arena = blockout_arena();
        let count = |kind: BlockKind| arena.blocks.iter().filter(|b| b.kind == kind).count();
        assert_eq!(count(BlockKind::Floor), 1);
        assert_eq!(count(BlockKind::Wall), 4);
        assert_eq!(count(BlockKind::Pillar), 2);
        assert_eq!(count(BlockKind::Crate), 5);
    }

    #[test]
    fn floor_top_is_at_y_zero() {
        let arena = blockout_arena();
        assert_eq!(arena.top_surface_at(0.0, 10.0), Some(0.0));
        assert_eq!(arena.top_surface_at(-14.0, -14.0), Some(0.0));
        // Au centre, la caisse monte à 1,2 m.
        assert_eq!(arena.top_surface_at(0.0, 0.0), Some(1.2));
    }

    #[test]
    fn spawn_is_clear_for_a_standing_player() {
        let arena = blockout_arena();
        let config = MoveConfig::default();
        let player = player_aabb(arena.spawn, config.stand_height, &config);
        let colliders = arena.colliders();
        // Le joueur touche le sol (face inférieure à y = 0) sans le chevaucher.
        assert!(!colliders.iter().any(|c| player.intersects(c)));
        assert!(arena.spawn.y == 0.0);
        // Un pas de simulation le pose au sol.
        let mut state = MoveState::new(arena.spawn, &config);
        crate::movement::step(
            &mut state,
            &Default::default(),
            &config,
            &colliders,
            1.0 / 64.0,
        );
        assert!(state.on_ground);
        assert!((state.position - arena.spawn).length() < 0.05);
    }

    #[test]
    fn targets_stand_on_open_floor() {
        let arena = blockout_arena();
        let config = MoveConfig::default();
        let half = vec3(0.4, 0.9, 0.4);
        for pos in target_positions() {
            assert_eq!(
                arena.top_surface_at(pos.x, pos.z),
                Some(0.0),
                "cible en {pos}"
            );
            let target_box = Aabb::from_center_half_extents(pos + Vec3::Y * half.y, half);
            for collider in arena.colliders() {
                // La cible touche le sol mais ne doit chevaucher aucun bloc.
                assert!(
                    !target_box.intersects(&collider),
                    "la cible en {pos} chevauche un bloc"
                );
            }
            let _ = config;
        }
    }

    #[test]
    fn arena_is_enclosed_by_walls() {
        let arena = blockout_arena();
        let colliders = arena.colliders();
        // Un rayon parti du centre vers +X doit toucher un mur avant 16 m.
        let hit = colliders
            .iter()
            .filter_map(|c| c.ray_hit(vec3(0.0, 1.0, 10.0), Vec3::X, 100.0))
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .expect("un mur doit être touché");
        assert!(
            (hit.distance - 15.0).abs() < 1e-3,
            "distance = {}",
            hit.distance
        );
        assert_eq!(hit.normal, vec3(-1.0, 0.0, 0.0));
    }

    #[test]
    fn spawn_point_is_inside_the_arena() {
        let arena = blockout_arena();
        assert!(!arena.point_inside_any_block(arena.spawn + Vec3::Y * 1.0));
    }
}
