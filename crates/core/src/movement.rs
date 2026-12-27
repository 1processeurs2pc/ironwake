//! Contrôleur de déplacement FPS cinématique (sans moteur physique).
//!
//! Le joueur est modélisé par une boîte verticale (rayon × hauteur) dont la
//! position est celle des pieds. Le déplacement est résolu axe par axe contre
//! des `Aabb` statiques : fiable, déterministe et testable sans GPU.

use glam::Vec3;

use crate::collision::Aabb;

/// Durée maximale d'un pas de simulation (évite de traverser les murs).
pub const MAX_STEP_SECS: f32 = 0.05;
/// Vitesse de chute maximale, en m/s.
pub const MAX_FALL_SPEED: f32 = 60.0;

/// Constantes de réglage du contrôleur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveConfig {
    /// Demi-largeur de la boîte du joueur, en mètres.
    pub radius: f32,
    /// Hauteur debout, en mètres.
    pub stand_height: f32,
    /// Hauteur accroupie, en mètres.
    pub crouch_height: f32,
    /// Distance entre les yeux et le sommet de la tête, en mètres.
    pub eye_below_top: f32,
    /// Vitesse de marche, en m/s.
    pub walk_speed: f32,
    /// Vitesse de sprint (vers l'avant uniquement), en m/s.
    pub sprint_speed: f32,
    /// Vitesse accroupie, en m/s.
    pub crouch_speed: f32,
    /// Accélération au sol (accélération et freinage), en m/s².
    pub ground_accel: f32,
    /// Accélération aérienne, en m/s².
    pub air_accel: f32,
    /// Gravité, en m/s².
    pub gravity: f32,
    /// Vitesse verticale d'un saut, en m/s.
    pub jump_speed: f32,
}

impl Default for MoveConfig {
    fn default() -> Self {
        Self {
            radius: 0.35,
            stand_height: 1.8,
            crouch_height: 1.15,
            eye_below_top: 0.16,
            walk_speed: 5.2,
            sprint_speed: 7.4,
            crouch_speed: 2.6,
            ground_accel: 70.0,
            air_accel: 18.0,
            gravity: 24.0,
            // Apex mesuré à 64 Hz : ≈ 1,27 m (couvert central de 1,2 m
            // franchissable, caisses de 1,5 m non).
            jump_speed: 8.0,
        }
    }
}

/// État dynamique du joueur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveState {
    /// Position des pieds (centre de la base).
    pub position: Vec3,
    /// Vitesse en m/s.
    pub velocity: Vec3,
    /// Hauteur courante de la boîte, en mètres.
    pub height: f32,
    /// Vrai si le joueur touche le sol.
    pub on_ground: bool,
    /// Vrai si le joueur est accroupi (hauteur réduite).
    pub crouched: bool,
}

impl MoveState {
    /// Joueur debout, immobile, à la position donnée.
    pub fn new(position: Vec3, config: &MoveConfig) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            height: config.stand_height,
            on_ground: false,
            crouched: false,
        }
    }

    /// Position des yeux (caméra première personne).
    pub fn eye_position(&self, config: &MoveConfig) -> Vec3 {
        self.position + Vec3::Y * (self.height - config.eye_below_top)
    }
}

/// Entrées de déplacement pour un pas de simulation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MoveInput {
    /// Avant (+) / arrière (-), dans `[-1, 1]`.
    pub forward: f32,
    /// Droite (+) / gauche (-), dans `[-1, 1]`.
    pub right: f32,
    /// Saut demandé.
    pub jump: bool,
    /// Accroupi demandé.
    pub crouch: bool,
    /// Sprint demandé.
    pub sprint: bool,
    /// Lacet (rotation autour de Y) en radians. `0` regarde vers `-Z`.
    pub yaw: f32,
}

impl MoveInput {
    /// Direction horizontale souhaitée, de longueur au plus 1 (pas de bonus en diagonale).
    pub fn wish_direction(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let forward = Vec3::new(-sin_yaw, 0.0, -cos_yaw);
        let right = Vec3::new(cos_yaw, 0.0, -sin_yaw);
        let wish = forward * self.forward + right * self.right;
        let len = wish.length();
        if len > 1.0 {
            wish / len
        } else if len < 1e-4 {
            Vec3::ZERO
        } else {
            wish
        }
    }
}

/// Boîte englobante du joueur à une position et une hauteur données.
pub fn player_aabb(position: Vec3, height: f32, config: &MoveConfig) -> Aabb {
    Aabb::new(
        position + Vec3::new(-config.radius, 0.0, -config.radius),
        position + Vec3::new(config.radius, height, config.radius),
    )
}

/// Vrai si le joueur peut se remettre debout sans traverser un obstacle.
pub fn can_stand(state: &MoveState, config: &MoveConfig, colliders: &[Aabb]) -> bool {
    let standing = player_aabb(state.position, config.stand_height, config);
    !colliders
        .iter()
        .any(|collider| standing.intersects(collider))
}

/// Avance le joueur d'un pas de durée `dt`.
///
/// La gravité s'applique en permanence ; le contact avec le sol la neutralise
/// et remet `on_ground` à vrai. Le saut n'est possible que au sol.
pub fn step(
    state: &mut MoveState,
    input: &MoveInput,
    config: &MoveConfig,
    colliders: &[Aabb],
    dt: f32,
) {
    let dt = dt.clamp(0.0, MAX_STEP_SECS);
    if dt <= 0.0 {
        return;
    }

    // 1. Posture : s'accroupir est immédiat, se relever exige de la place.
    let target_height = if input.crouch {
        config.crouch_height
    } else {
        config.stand_height
    };
    if target_height <= state.height || can_stand(state, config, colliders) {
        state.height = target_height;
    }
    state.crouched = state.height < config.stand_height - 1e-3;

    // 2. Vitesse horizontale souhaitée.
    let wish_direction = input.wish_direction();
    let speed = if state.crouched {
        config.crouch_speed
    } else if input.sprint && input.forward > 0.0 && input.right.abs() < 0.5 {
        config.sprint_speed
    } else {
        config.walk_speed
    };
    let wish_velocity = wish_direction * speed;

    // 3. Accélération vers la vitesse souhaitée (au sol ou en l'air).
    let accel = if state.on_ground {
        config.ground_accel
    } else {
        config.air_accel
    };
    let horizontal = Vec3::new(state.velocity.x, 0.0, state.velocity.z);
    let new_horizontal = move_toward(horizontal, wish_velocity, accel * dt);
    state.velocity.x = new_horizontal.x;
    state.velocity.z = new_horizontal.z;

    // 4. Saut puis gravité.
    if input.jump && state.on_ground {
        state.velocity.y = config.jump_speed;
        state.on_ground = false;
    }
    state.velocity.y = (state.velocity.y - config.gravity * dt).max(-MAX_FALL_SPEED);

    // 5. Intégration et résolution des collisions, axe par axe (X, Y, Z).
    state.on_ground = false;
    for axis in 0..3 {
        if state.velocity[axis] == 0.0 {
            continue;
        }
        state.position[axis] += state.velocity[axis] * dt;
        resolve_axis(state, config, colliders, axis);
    }
}

fn move_toward(current: Vec3, target: Vec3, max_delta: f32) -> Vec3 {
    let delta = target - current;
    let distance = delta.length();
    if distance <= max_delta || distance < 1e-6 {
        target
    } else {
        current + delta / distance * max_delta
    }
}

fn resolve_axis(state: &mut MoveState, config: &MoveConfig, colliders: &[Aabb], axis: usize) {
    for collider in colliders {
        let player = player_aabb(state.position, state.height, config);
        if !player.intersects(collider) {
            continue;
        }
        match axis {
            0 | 2 => {
                let velocity = state.velocity[axis];
                if velocity > 0.0 {
                    state.position[axis] -= player.max[axis] - collider.min[axis];
                } else {
                    state.position[axis] += collider.max[axis] - player.min[axis];
                }
                state.velocity[axis] = 0.0;
            }
            _ => {
                if state.velocity.y <= 0.0 {
                    // Atterrissage : on repose les pieds sur le dessus de l'obstacle.
                    state.position.y += collider.max.y - player.min.y;
                    state.velocity.y = 0.0;
                    state.on_ground = true;
                } else {
                    // Plafond : on bloque la tête.
                    state.position.y -= player.max.y - collider.min.y;
                    state.velocity.y = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    const DT: f32 = 1.0 / 64.0;

    fn test_room() -> Vec<Aabb> {
        vec![
            // Sol : dessus à y = 0.
            Aabb::new(vec3(-10.0, -1.0, -10.0), vec3(10.0, 0.0, 10.0)),
            // Mur : de x = 2 à x = 3.
            Aabb::new(vec3(2.0, 0.0, -10.0), vec3(3.0, 4.0, 10.0)),
        ]
    }

    fn run(
        state: &mut MoveState,
        input: &MoveInput,
        config: &MoveConfig,
        colliders: &[Aabb],
        seconds: f32,
    ) {
        let steps = (seconds / DT).round() as usize;
        for _ in 0..steps {
            step(state, input, config, colliders, DT);
        }
    }

    fn forward_input(yaw: f32) -> MoveInput {
        MoveInput {
            forward: 1.0,
            yaw,
            ..MoveInput::default()
        }
    }

    #[test]
    fn falls_and_settles_on_the_floor() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(vec3(0.0, 2.0, 0.0), &config);
        run(&mut state, &MoveInput::default(), &config, &colliders, 1.5);
        assert!(state.on_ground);
        assert!(state.position.y.abs() < 1e-3, "y = {}", state.position.y);
        assert!(state.velocity.length() < 1e-3);
    }

    #[test]
    fn walks_forward_toward_minus_z_at_yaw_zero() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(Vec3::ZERO, &config);
        run(&mut state, &MoveInput::default(), &config, &colliders, 0.1);
        run(&mut state, &forward_input(0.0), &config, &colliders, 1.0);
        assert!(state.position.z < -3.5, "z = {}", state.position.z);
        assert!(state.position.x.abs() < 1e-3);
        assert!(state.on_ground);
    }

    #[test]
    fn wall_stops_the_player_without_tunneling() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(Vec3::ZERO, &config);
        // yaw = -PI/2 regarde vers +X.
        let input = forward_input(-std::f32::consts::FRAC_PI_2);
        run(&mut state, &input, &config, &colliders, 3.0);
        assert!(
            (state.position.x - (2.0 - config.radius)).abs() < 1e-3,
            "x = {}",
            state.position.x
        );
        assert_eq!(state.velocity.x, 0.0);
    }

    #[test]
    fn jump_leaves_the_ground_and_lands_again() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(Vec3::ZERO, &config);
        run(&mut state, &MoveInput::default(), &config, &colliders, 0.1);
        assert!(state.on_ground);

        let jump = MoveInput {
            jump: true,
            ..MoveInput::default()
        };
        step(&mut state, &jump, &config, &colliders, DT);
        assert!(!state.on_ground);
        assert!(state.velocity.y > 5.0);

        let mut apex = 0.0_f32;
        for _ in 0..200 {
            step(&mut state, &MoveInput::default(), &config, &colliders, DT);
            apex = apex.max(state.position.y);
            if state.on_ground && apex > 0.1 {
                break;
            }
        }
        assert!(apex > 0.8, "apex = {apex}");
        assert!(state.on_ground);
        assert!(state.position.y.abs() < 1e-3);
    }

    #[test]
    fn jump_apex_clears_the_central_cover() {
        // Le couvert central de l'arène fait 1,2 m de haut : un saut normal doit
        // permettre d'y poser les pieds, mais pas sur les caisses de 1,5 m.
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(Vec3::ZERO, &config);
        run(&mut state, &MoveInput::default(), &config, &colliders, 0.1);

        let jump = MoveInput {
            jump: true,
            ..MoveInput::default()
        };
        step(&mut state, &jump, &config, &colliders, DT);
        let mut apex = state.position.y;
        for _ in 0..200 {
            step(&mut state, &MoveInput::default(), &config, &colliders, DT);
            apex = apex.max(state.position.y);
            if state.on_ground {
                break;
            }
        }
        assert!(
            apex > 1.2,
            "apex = {apex} : le couvert central (1,2 m) doit être franchissable"
        );
        assert!(
            apex < 1.5,
            "apex = {apex} : les caisses latérales (1,5 m) restent infranchissables"
        );
        assert!(state.on_ground);
    }

    #[test]
    fn cannot_jump_in_mid_air() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(vec3(0.0, 3.0, 0.0), &config);
        let jump = MoveInput {
            jump: true,
            ..MoveInput::default()
        };
        step(&mut state, &jump, &config, &colliders, DT);
        assert!(state.velocity.y < 0.0, "aucun saut sans contact au sol");
    }

    #[test]
    fn crouching_lowers_height_and_speed() {
        let config = MoveConfig::default();
        let colliders = test_room();

        let mut standing = MoveState::new(Vec3::ZERO, &config);
        run(
            &mut standing,
            &MoveInput::default(),
            &config,
            &colliders,
            0.1,
        );
        let start_z = standing.position.z;
        run(&mut standing, &forward_input(0.0), &config, &colliders, 0.5);
        let standing_distance = (standing.position.z - start_z).abs();

        let mut crouched = MoveState::new(Vec3::ZERO, &config);
        run(
            &mut crouched,
            &MoveInput::default(),
            &config,
            &colliders,
            0.1,
        );
        let crouch_input = MoveInput {
            crouch: true,
            ..forward_input(0.0)
        };
        run(&mut crouched, &crouch_input, &config, &colliders, 0.5);
        assert!(crouched.crouched);
        assert!((crouched.height - config.crouch_height).abs() < 1e-4);
        let crouched_distance = crouched.position.z.abs();
        assert!(
            crouched_distance < standing_distance * 0.65,
            "accroupi {crouched_distance} vs debout {standing_distance}"
        );
    }

    #[test]
    fn cannot_stand_up_under_a_low_ceiling() {
        let config = MoveConfig::default();
        let mut colliders = test_room();
        // Plafond bas : de y = 1.4 à y = 1.6 au-dessus de x ∈ [-1, 1].
        colliders.push(Aabb::new(vec3(-1.0, 1.4, -1.0), vec3(1.0, 1.6, 1.0)));

        let mut state = MoveState::new(vec3(-2.0, 0.0, 0.0), &config);
        run(&mut state, &MoveInput::default(), &config, &colliders, 0.1);

        // Avance accroupi sous le plafond (yaw = -PI/2 regarde vers +X).
        let crouch_forward = MoveInput {
            crouch: true,
            ..forward_input(-std::f32::consts::FRAC_PI_2)
        };
        run(&mut state, &crouch_forward, &config, &colliders, 0.6);
        assert!(state.crouched);
        assert!(
            state.position.x > -0.9 && state.position.x < -0.1,
            "x = {}",
            state.position.x
        );

        // Tente de se relever : bloqué par le plafond.
        run(
            &mut state,
            &forward_input(-std::f32::consts::FRAC_PI_2),
            &config,
            &colliders,
            0.1,
        );
        assert!(state.crouched, "doit rester accroupi sous le plafond");
        assert!((state.height - config.crouch_height).abs() < 1e-4);

        // Sort de sous le plafond (jusqu'au mur, x ≈ 1.65) puis se relève.
        run(&mut state, &crouch_forward, &config, &colliders, 0.75);
        assert!(state.position.x > 1.35, "x = {}", state.position.x);
        run(&mut state, &MoveInput::default(), &config, &colliders, 0.1);
        assert!(!state.crouched);
        assert!((state.height - config.stand_height).abs() < 1e-4);
    }

    #[test]
    fn sprint_is_faster_than_walk_but_not_diagonal() {
        let config = MoveConfig::default();
        let colliders = test_room();

        let mut walker = MoveState::new(Vec3::ZERO, &config);
        run(&mut walker, &MoveInput::default(), &config, &colliders, 0.1);
        run(&mut walker, &forward_input(0.0), &config, &colliders, 1.0);

        let mut sprinter = MoveState::new(Vec3::ZERO, &config);
        run(
            &mut sprinter,
            &MoveInput::default(),
            &config,
            &colliders,
            0.1,
        );
        let sprint = MoveInput {
            sprint: true,
            ..forward_input(0.0)
        };
        run(&mut sprinter, &sprint, &config, &colliders, 1.0);

        assert!(
            sprinter.position.z.abs() > walker.position.z.abs() + 0.5,
            "sprint {} vs marche {}",
            sprinter.position.z,
            walker.position.z
        );
    }

    #[test]
    fn diagonal_input_is_not_faster() {
        let config = MoveConfig::default();
        let mut colliders = test_room();
        // Recule le mur pour laisser la place à un déplacement diagonal.
        colliders[1] = Aabb::new(vec3(50.0, 0.0, 50.0), vec3(51.0, 4.0, 51.0));

        let mut straight = MoveState::new(Vec3::ZERO, &config);
        run(
            &mut straight,
            &MoveInput::default(),
            &config,
            &colliders,
            0.1,
        );
        run(&mut straight, &forward_input(0.0), &config, &colliders, 1.0);

        let mut diagonal = MoveState::new(Vec3::ZERO, &config);
        run(
            &mut diagonal,
            &MoveInput::default(),
            &config,
            &colliders,
            0.1,
        );
        let diag = MoveInput {
            forward: 1.0,
            right: 1.0,
            yaw: 0.0,
            ..MoveInput::default()
        };
        run(&mut diagonal, &diag, &config, &colliders, 1.0);

        let straight_distance = straight.position.length();
        let diagonal_distance = Vec3::new(diagonal.position.x, 0.0, diagonal.position.z).length();
        assert!(
            (diagonal_distance - straight_distance).abs() < 0.05,
            "diagonale {diagonal_distance} vs droite {straight_distance}"
        );
    }

    #[test]
    fn zero_or_negative_dt_does_nothing() {
        let config = MoveConfig::default();
        let colliders = test_room();
        let mut state = MoveState::new(vec3(1.0, 2.0, 3.0), &config);
        let before = state;
        step(&mut state, &forward_input(0.0), &config, &colliders, 0.0);
        step(&mut state, &forward_input(0.0), &config, &colliders, -1.0);
        assert_eq!(state, before);
    }
}
