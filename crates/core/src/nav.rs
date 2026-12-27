//! Navigation sur grille : grille marchable dérivée de l'arène, recherche A*
//! à 8 directions (sans couper les coins), lissage du chemin et glissement
//! d'un agent contre les colliders.
//!
//! La grille est construite à partir des mêmes blocs que la collision
//! (`Arena::colliders`) : un ennemi ne peut pas planifier un chemin à travers
//! un mur ou une caisse.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use glam::{Vec2, Vec3};

use crate::collision::Aabb;
use crate::level::{Arena, BlockKind};

/// Taille d'une cellule de la grille, en mètres.
pub const NAV_CELL_SIZE: f32 = 0.5;
/// Nombre maximal d'anneaux explorés pour rattacher un point à une cellule marchable.
const MAX_SNAP_RINGS: isize = 6;
/// Marge de dégagement (m) appliquée après une poussée hors d'un collider,
/// pour éviter qu'une erreur d'arrondi ne laisse l'agent en contact strict.
const SEPARATION_SKIN: f32 = 1e-3;
/// Facteur d'échantillonnage du segment de visibilité (fraction de cellule).
const LINE_SAMPLE_FRACTION: f32 = 0.25;

const SQRT_2: f32 = std::f32::consts::SQRT_2;

const NEIGHBORS: [(isize, isize); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

/// Grille de navigation marchable, alignée sur le plan XZ du sol de l'arène.
#[derive(Debug, Clone)]
pub struct NavGrid {
    origin_x: f32,
    origin_z: f32,
    floor_y: f32,
    cell_size: f32,
    cols: usize,
    rows: usize,
    walkable: Vec<bool>,
}

impl NavGrid {
    /// Construit la grille à partir du sol de l'arène pour un agent de rayon
    /// `agent_radius` et de hauteur `agent_height` (en mètres).
    ///
    /// Une cellule est marchable si la boîte de l'agent centrée sur la cellule
    /// (posée sur le sol) ne chevauche aucun collider de l'arène. Sans bloc de
    /// sol, la grille est vide.
    pub fn from_arena(arena: &Arena, agent_radius: f32, agent_height: f32) -> Self {
        let floors: Vec<_> = arena
            .blocks
            .iter()
            .filter(|block| block.kind == BlockKind::Floor)
            .collect();
        if floors.is_empty() {
            return Self {
                origin_x: 0.0,
                origin_z: 0.0,
                floor_y: 0.0,
                cell_size: NAV_CELL_SIZE,
                cols: 0,
                rows: 0,
                walkable: Vec::new(),
            };
        }

        let min_x = floors
            .iter()
            .map(|b| b.center.x - b.half_extents.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = floors
            .iter()
            .map(|b| b.center.x + b.half_extents.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let min_z = floors
            .iter()
            .map(|b| b.center.z - b.half_extents.z)
            .fold(f32::INFINITY, f32::min);
        let max_z = floors
            .iter()
            .map(|b| b.center.z + b.half_extents.z)
            .fold(f32::NEG_INFINITY, f32::max);
        let floor_y = floors
            .iter()
            .map(|b| b.center.y + b.half_extents.y)
            .fold(f32::NEG_INFINITY, f32::max);

        let cell_size = NAV_CELL_SIZE;
        let cols = (((max_x - min_x) / cell_size).floor() as usize).max(0);
        let rows = (((max_z - min_z) / cell_size).floor() as usize).max(0);
        let colliders = arena.colliders();
        let radius = agent_radius.max(0.0);
        let half_height = (agent_height * 0.5).max(0.05);

        let mut walkable = vec![false; cols * rows];
        for row in 0..rows {
            for col in 0..cols {
                let center = Vec3::new(
                    min_x + (col as f32 + 0.5) * cell_size,
                    floor_y + half_height,
                    min_z + (row as f32 + 0.5) * cell_size,
                );
                let agent =
                    Aabb::from_center_half_extents(center, Vec3::new(radius, half_height, radius));
                let free = !colliders.iter().any(|collider| agent.intersects(collider));
                walkable[row * cols + col] = free;
            }
        }

        Self {
            origin_x: min_x,
            origin_z: min_z,
            floor_y,
            cell_size,
            cols,
            rows,
            walkable,
        }
    }

    /// Vrai si la grille ne contient aucune cellule (arène sans sol).
    pub fn is_empty(&self) -> bool {
        self.cols == 0 || self.rows == 0
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    /// Nombre total de cellules marchables.
    pub fn walkable_count(&self) -> usize {
        self.walkable.iter().filter(|w| **w).count()
    }

    fn index(&self, col: usize, row: usize) -> usize {
        row * self.cols + col
    }

    /// Vrai si la cellule `(col, row)` existe et est marchable.
    pub fn is_walkable(&self, col: isize, row: isize) -> bool {
        if col < 0 || row < 0 {
            return false;
        }
        let (col, row) = (col as usize, row as usize);
        col < self.cols && row < self.rows && self.walkable[self.index(col, row)]
    }

    /// Indices de cellule (éventuellement hors bornes) contenant un point du monde.
    fn cell_of(&self, point: Vec3) -> (isize, isize) {
        let col = ((point.x - self.origin_x) / self.cell_size).floor() as isize;
        let row = ((point.z - self.origin_z) / self.cell_size).floor() as isize;
        (col, row)
    }

    /// Centre au sol de la cellule `(col, row)`.
    pub fn cell_center(&self, col: usize, row: usize) -> Vec3 {
        Vec3::new(
            self.origin_x + (col as f32 + 0.5) * self.cell_size,
            self.floor_y,
            self.origin_z + (row as f32 + 0.5) * self.cell_size,
        )
    }

    /// Vrai si le point du monde tombe dans une cellule marchable.
    pub fn is_walkable_world(&self, point: Vec3) -> bool {
        let (col, row) = self.cell_of(point);
        self.is_walkable(col, row)
    }

    /// Cellule marchable la plus proche dans un rayon de `max_rings` anneaux.
    pub fn nearest_walkable(
        &self,
        col: isize,
        row: isize,
        max_rings: isize,
    ) -> Option<(usize, usize)> {
        if self.is_walkable(col, row) {
            return Some((col as usize, row as usize));
        }
        for ring in 1..=max_rings.max(0) {
            let mut best: Option<(usize, usize)> = None;
            let mut best_distance = f32::INFINITY;
            for dr in -ring..=ring {
                for dc in -ring..=ring {
                    if dc.abs() != ring && dr.abs() != ring {
                        continue;
                    }
                    let (c, r) = (col + dc, row + dr);
                    if self.is_walkable(c, r) {
                        let distance = ((dc * dc + dr * dr) as f32).sqrt();
                        if distance < best_distance {
                            best_distance = distance;
                            best = Some((c as usize, r as usize));
                        }
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }

    /// Vrai si le segment horizontal `from → to` ne traverse que des cellules marchables.
    pub fn has_clear_line(&self, from: Vec3, to: Vec3) -> bool {
        if self.is_empty() {
            return false;
        }
        let delta = to - from;
        let distance = Vec2::new(delta.x, delta.z).length();
        if distance < 1e-4 {
            return self.is_walkable_world(from);
        }
        let step_length = (self.cell_size * LINE_SAMPLE_FRACTION).max(1e-3);
        let steps = (distance / step_length).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            if !self.is_walkable_world(from + delta * t) {
                return false;
            }
        }
        true
    }

    /// Cherche un chemin de `start` à `goal` (positions au sol, en mètres).
    ///
    /// Les points de départ et d'arrivée sont rattachés à la cellule marchable
    /// la plus proche (rayon de 6 cellules, soit 3 m). Retourne `None` si aucun
    /// chemin n'existe ou si la grille est vide. Le résultat est une liste de
    /// points de passage (centres de cellules, lissés) qui exclut la cellule de
    /// départ et se termine dans la cellule d'arrivée.
    pub fn find_path(&self, start: Vec3, goal: Vec3) -> Option<Vec<Vec3>> {
        if self.is_empty() {
            return None;
        }
        let (start_col, start_row) = self.cell_of(start);
        let (goal_col, goal_row) = self.cell_of(goal);
        let (start_col, start_row) = self.nearest_walkable(start_col, start_row, MAX_SNAP_RINGS)?;
        let (goal_col, goal_row) = self.nearest_walkable(goal_col, goal_row, MAX_SNAP_RINGS)?;
        let start_index = self.index(start_col, start_row);
        let goal_index = self.index(goal_col, goal_row);
        if start_index == goal_index {
            return Some(vec![self.cell_center(goal_col, goal_row)]);
        }

        let cells = self.astar(start_index, goal_index)?;
        let points: Vec<Vec3> = cells
            .iter()
            .skip(1)
            .map(|&index| {
                let col = index % self.cols;
                let row = index / self.cols;
                self.cell_center(col, row)
            })
            .collect();
        Some(self.smooth(start, &points))
    }

    /// Lissage « ficelle tendue » : ne garde que les points de passage utiles.
    fn smooth(&self, start: Vec3, points: &[Vec3]) -> Vec<Vec3> {
        if points.len() <= 1 {
            return points.to_vec();
        }
        let mut result = Vec::new();
        let mut anchor = start;
        let mut index = 0;
        while index < points.len() {
            let mut furthest = index;
            let mut candidate = index + 1;
            while candidate < points.len() && self.has_clear_line(anchor, points[candidate]) {
                furthest = candidate;
                candidate += 1;
            }
            result.push(points[furthest]);
            anchor = points[furthest];
            index = furthest + 1;
        }
        result
    }

    fn heuristic(&self, a: usize, b: usize) -> f32 {
        let (ac, ar) = (a % self.cols, a / self.cols);
        let (bc, br) = (b % self.cols, b / self.cols);
        let dx = ac.abs_diff(bc) as f32;
        let dy = ar.abs_diff(br) as f32;
        let smallest = dx.min(dy);
        (dx + dy) + (SQRT_2 - 2.0) * smallest
    }

    fn astar(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        let total = self.cols * self.rows;
        let mut g_cost = vec![f32::INFINITY; total];
        let mut came_from = vec![usize::MAX; total];
        let mut closed = vec![false; total];
        let mut open = BinaryHeap::new();

        g_cost[start] = 0.0;
        open.push(OpenNode {
            f: self.heuristic(start, goal),
            index: start,
        });

        while let Some(OpenNode { index, .. }) = open.pop() {
            if closed[index] {
                continue;
            }
            closed[index] = true;
            if index == goal {
                let mut path = vec![goal];
                let mut current = goal;
                while current != start {
                    let previous = came_from[current];
                    if previous == usize::MAX {
                        return None;
                    }
                    path.push(previous);
                    current = previous;
                }
                path.reverse();
                return Some(path);
            }

            let col = (index % self.cols) as isize;
            let row = (index / self.cols) as isize;
            for (dc, dr) in NEIGHBORS {
                let (nc, nr) = (col + dc, row + dr);
                if !self.is_walkable(nc, nr) {
                    continue;
                }
                let diagonal = dc != 0 && dr != 0;
                if diagonal
                    && (!self.is_walkable(col + dc, row) || !self.is_walkable(col, row + dr))
                {
                    // Pas de coupe de coin : les deux cellules cardinales doivent être libres.
                    continue;
                }
                let neighbor = self.index(nc as usize, nr as usize);
                if closed[neighbor] {
                    continue;
                }
                let step_cost = if diagonal { SQRT_2 } else { 1.0 };
                let tentative = g_cost[index] + step_cost;
                if tentative < g_cost[neighbor] {
                    g_cost[neighbor] = tentative;
                    came_from[neighbor] = index;
                    open.push(OpenNode {
                        f: tentative + self.heuristic(neighbor, goal),
                        index: neighbor,
                    });
                }
            }
        }
        None
    }
}

/// Élément du tas d'ouverture d'A* (le plus petit `f` sort en premier).
#[derive(Debug, Clone, Copy, PartialEq)]
struct OpenNode {
    f: f32,
    index: usize,
}

impl Eq for OpenNode {}

impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .total_cmp(&self.f)
            .then_with(|| other.index.cmp(&self.index))
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Déplace un agent (boîte de demi-taille `half_extents`, pieds à `position`)
/// de `delta` en glissant contre les colliders, axe par axe (X puis Z).
///
/// L'axe Y n'est pas modifié : les ennemis restent au sol de l'arène.
pub fn slide_move(position: Vec3, delta: Vec3, half_extents: Vec3, colliders: &[Aabb]) -> Vec3 {
    let mut position = position;
    let half = Vec3::new(
        half_extents.x.abs(),
        half_extents.y.abs(),
        half_extents.z.abs(),
    );
    for axis in [0, 2] {
        if delta[axis] == 0.0 {
            continue;
        }
        position[axis] += delta[axis];
        for collider in colliders {
            let agent = Aabb::from_center_half_extents(position + Vec3::Y * half.y, half);
            if !agent.intersects(collider) {
                continue;
            }
            if delta[axis] > 0.0 {
                position[axis] -= agent.max[axis] - collider.min[axis] + SEPARATION_SKIN;
            } else {
                position[axis] += collider.max[axis] - agent.min[axis] + SEPARATION_SKIN;
            }
        }
    }
    position
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Block, blockout_arena, target_positions};
    use glam::vec3;

    fn blockout_grid() -> NavGrid {
        NavGrid::from_arena(&blockout_arena(), 0.4, 1.8)
    }

    fn path_length(path: &[Vec3]) -> f32 {
        path.windows(2)
            .map(|pair| {
                let d = pair[1] - pair[0];
                Vec2::new(d.x, d.z).length()
            })
            .sum()
    }

    #[test]
    fn grid_covers_the_blockout_floor() {
        let grid = blockout_grid();
        assert!(!grid.is_empty());
        assert_eq!(grid.cols(), 60, "30 m / 0,5 m");
        assert_eq!(grid.rows(), 60);
        assert!(
            grid.walkable_count() > 3000,
            "la majeure partie du sol est libre"
        );
        // Point d'apparition et cibles : marchables.
        let arena = blockout_arena();
        assert!(grid.is_walkable_world(arena.spawn));
        for target in target_positions() {
            assert!(grid.is_walkable_world(target), "cible en {target}");
        }
        // Caisse centrale, pilier, bord de mur : non marchables.
        assert!(!grid.is_walkable_world(vec3(0.0, 0.0, 0.0)));
        assert!(!grid.is_walkable_world(vec3(-5.0, 0.0, -5.0)));
        assert!(!grid.is_walkable_world(vec3(14.75, 0.0, 0.0)));
        assert!(!grid.is_walkable_world(vec3(0.0, 0.0, 14.75)));
    }

    #[test]
    fn empty_arena_gives_an_empty_grid() {
        let arena = Arena {
            blocks: Vec::new(),
            spawn: Vec3::ZERO,
            spawn_yaw: 0.0,
        };
        let grid = NavGrid::from_arena(&arena, 0.4, 1.8);
        assert!(grid.is_empty());
        assert_eq!(grid.walkable_count(), 0);
        assert!(grid.find_path(Vec3::ZERO, vec3(1.0, 0.0, 0.0)).is_none());
        assert!(!grid.has_clear_line(Vec3::ZERO, Vec3::ZERO));
    }

    #[test]
    fn finds_a_path_from_spawn_to_each_target() {
        let grid = blockout_grid();
        let spawn = blockout_arena().spawn;
        for target in target_positions() {
            let path = grid
                .find_path(spawn, target)
                .unwrap_or_else(|| panic!("aucun chemin vers {target}"));
            assert!(!path.is_empty());
            let end = *path.last().unwrap();
            let distance_to_goal = Vec2::new(end.x - target.x, end.z - target.z).length();
            assert!(
                distance_to_goal < 0.6,
                "fin de chemin trop loin : {distance_to_goal}"
            );
            let length = path_length(&path);
            assert!(length < 40.0, "chemin anormalement long : {length}");
            // Tous les points de passage sont marchables.
            for point in &path {
                assert!(
                    grid.is_walkable_world(*point),
                    "point non marchable : {point}"
                );
            }
            // Chaque segment entre points de passage est dégagé.
            let mut previous = spawn;
            for point in &path {
                assert!(
                    grid.has_clear_line(previous, *point),
                    "segment {previous} → {point} non dégagé"
                );
                previous = *point;
            }
        }
    }

    #[test]
    fn path_goes_around_the_central_cover() {
        let grid = blockout_grid();
        let spawn = vec3(0.0, 0.0, 10.0);
        let target = vec3(0.0, 0.0, -11.0);
        let path = grid
            .find_path(spawn, target)
            .expect("chemin direct bloqué au centre");
        // La ligne droite passe par la caisse centrale (|x| ≤ 1, |z| ≤ 0.5) : le
        // chemin doit la contourner.
        assert!(
            !grid.has_clear_line(spawn, target),
            "la ligne droite doit être bloquée par le couvert central"
        );
        for point in &path {
            let inside_cover = point.x.abs() < 1.0 && point.z.abs() < 0.5;
            assert!(!inside_cover, "point de passage dans le couvert : {point}");
            assert!(grid.is_walkable_world(*point));
        }
        // Détour : plus long que la ligne droite (21 m) mais raisonnable.
        let length =
            path_length(&path) + (Vec2::new(path[0].x - spawn.x, path[0].z - spawn.z)).length();
        assert!(
            length > 21.0 && length < 26.0,
            "longueur du détour : {length}"
        );
    }

    #[test]
    fn path_detours_around_a_pillar() {
        let grid = blockout_grid();
        let start = vec3(-5.0, 0.0, -2.0);
        let goal = vec3(-5.0, 0.0, -8.0);
        assert!(
            !grid.has_clear_line(start, goal),
            "le pilier bloque la ligne droite"
        );
        let path = grid
            .find_path(start, goal)
            .expect("contournement du pilier");
        assert!(path.len() >= 2, "un détour demande au moins deux points");
        let mut goes_around = false;
        for point in &path {
            assert!(grid.is_walkable_world(*point));
            let inside_pillar = (point.x + 5.0).abs() < 0.9 && (point.z + 5.0).abs() < 0.9;
            assert!(!inside_pillar, "point de passage dans le pilier : {point}");
            if (point.x + 5.0).abs() > 0.9 {
                goes_around = true;
            }
        }
        assert!(
            goes_around,
            "le chemin doit passer à côté du pilier (x ≠ -5)"
        );
        let first_leg = Vec2::new(path[0].x - start.x, path[0].z - start.z).length();
        let length = first_leg + path_length(&path);
        assert!(
            length > 6.1,
            "le détour doit être plus long que la ligne droite (6 m) : {length}"
        );
        assert!(length < 12.0, "détour trop long : {length}");
        let end = *path.last().unwrap();
        assert!((Vec2::new(end.x - goal.x, end.z - goal.z)).length() < 0.6);
    }

    #[test]
    fn sealed_room_is_unreachable() {
        // Sol 12 × 12 m avec une pièce fermée de 3 × 3 m intérieurs (murs de 0,5 m).
        let mut blocks = vec![Block {
            center: vec3(0.0, -0.25, 0.0),
            half_extents: vec3(6.0, 0.25, 6.0),
            kind: BlockKind::Floor,
        }];
        let wall = |center: Vec3, half_extents: Vec3| Block {
            center,
            half_extents,
            kind: BlockKind::Wall,
        };
        blocks.push(wall(vec3(1.75, 1.0, 3.5), vec3(0.25, 1.0, 2.25)));
        blocks.push(wall(vec3(5.25, 1.0, 3.5), vec3(0.25, 1.0, 2.25)));
        blocks.push(wall(vec3(3.5, 1.0, 1.75), vec3(2.0, 1.0, 0.25)));
        blocks.push(wall(vec3(3.5, 1.0, 5.25), vec3(2.0, 1.0, 0.25)));
        let arena = Arena {
            blocks,
            spawn: Vec3::ZERO,
            spawn_yaw: 0.0,
        };
        let grid = NavGrid::from_arena(&arena, 0.35, 1.8);
        assert!(
            grid.is_walkable_world(vec3(3.5, 0.0, 3.5)),
            "l'intérieur est marchable"
        );
        assert!(
            grid.find_path(vec3(0.0, 0.0, 0.0), vec3(3.5, 0.0, 3.5))
                .is_none(),
            "la pièce fermée est inaccessible"
        );
        assert!(
            grid.find_path(vec3(3.5, 0.0, 3.5), vec3(0.0, 0.0, 0.0))
                .is_none(),
            "on ne sort pas non plus de la pièce fermée"
        );
        // Un point libre du même côté reste accessible.
        assert!(
            grid.find_path(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 5.0))
                .is_some()
        );
    }

    #[test]
    fn start_or_goal_inside_obstacle_snaps_to_nearest_walkable_cell() {
        let grid = blockout_grid();
        // Départ dans la caisse centrale (non marchable), arrivée sur une cible.
        let path = grid.find_path(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, -11.0));
        let path = path.expect("le départ doit être rattaché à une cellule libre voisine");
        assert!(!path.is_empty());
        for point in &path {
            assert!(grid.is_walkable_world(*point));
        }
        // Arrivée dans la caisse centrale : le chemin s'arrête à côté.
        let path = grid
            .find_path(blockout_arena().spawn, vec3(0.0, 0.0, 0.0))
            .expect("l'arrivée doit être rattachée à une cellule libre voisine");
        let end = *path.last().unwrap();
        assert!(grid.is_walkable_world(end));
        assert!((end.x.abs() - 1.75).abs() < 0.6 || (end.z.abs() - 1.0).abs() < 0.6);
    }

    #[test]
    fn adjacent_walkable_cells_have_a_clear_line() {
        let grid = blockout_grid();
        let a = grid.cell_center(30, 40);
        let b = grid.cell_center(31, 40);
        let c = grid.cell_center(31, 41);
        assert!(grid.has_clear_line(a, b));
        assert!(
            grid.has_clear_line(a, c) || !grid.has_clear_line(a, b) || !grid.is_walkable(31, 41)
        );
        // Le centre du couvert central est derrière une ligne non dégagée.
        assert!(!grid.has_clear_line(vec3(0.0, 0.0, 3.0), vec3(0.0, 0.0, -3.0)));
    }

    #[test]
    fn slide_move_stops_at_walls_and_slides_along_them() {
        let colliders = vec![
            // Sol (sans effet : y inchangé).
            Aabb::new(vec3(-10.0, -1.0, -10.0), vec3(10.0, 0.0, 10.0)),
            // Mur : de x = 2 à x = 3 sur toute la largeur.
            Aabb::new(vec3(2.0, 0.0, -10.0), vec3(3.0, 4.0, 10.0)),
        ];
        let half = vec3(0.4, 0.9, 0.4);
        let start = Vec3::ZERO;

        // Choc frontal : stoppé au contact du mur (avec une petite marge de dégagement).
        let end = slide_move(start, vec3(3.0, 0.0, 0.0), half, &colliders);
        assert!((end.x - 1.599).abs() < 2e-3, "x = {}", end.x);
        assert!(
            end.x < 1.6,
            "l'agent ne doit pas pénétrer le mur : {}",
            end.x
        );
        assert_eq!(end.z, 0.0);

        // Mouvement diagonal : X bloqué, Z continue (glissement).
        let end = slide_move(start, vec3(3.0, 0.0, 1.5), half, &colliders);
        assert!((end.x - 1.599).abs() < 2e-3, "x = {}", end.x);
        assert!((end.z - 1.5).abs() < 1e-4, "z = {}", end.z);

        // Sans obstacle, le déplacement est intact.
        let end = slide_move(start, vec3(0.3, 0.0, -0.4), half, &colliders);
        assert!((end.x - 0.3).abs() < 1e-5);
        assert!((end.z + 0.4).abs() < 1e-5);
        assert_eq!(end.y, 0.0);
    }

    #[test]
    fn slide_move_never_ends_inside_a_collider() {
        let arena = blockout_arena();
        let colliders = arena.colliders();
        let half = vec3(0.4, 0.9, 0.4);
        let mut position = arena.spawn;
        // Pousse l'agent vers le couvert central par petits pas.
        let target = vec3(0.0, 0.0, 0.0);
        for _ in 0..400 {
            let to = target - position;
            let distance = Vec2::new(to.x, to.z).length();
            if distance < 1e-3 {
                break;
            }
            let step = Vec2::new(to.x, to.z) / distance * 0.08;
            position = slide_move(position, vec3(step.x, 0.0, step.y), half, &colliders);
            let box_now = Aabb::from_center_half_extents(position + Vec3::Y * half.y, half);
            for collider in &colliders {
                assert!(
                    !box_now.intersects(collider),
                    "agent encastré en {position} dans {collider:?}"
                );
            }
        }
        // Il a bien été arrêté avant le centre (caisse à |x| ≤ 1, |z| ≤ 0.5).
        assert!(
            position.z > 0.5,
            "l'agent ne doit pas traverser la caisse : {position}"
        );
    }
}
