//! Lecture des entrées et intention du joueur.
//!
//! Un seul système lit le clavier et la souris et remplit `PlayerIntent` pour
//! la frame. Les autres modules (caméra, joueur, armes) ne connaissent que
//! cette ressource : les touches ne sont mappées qu'ici.

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::{
    app_state::{AppState, GameOver, Paused, gameplay_active, gameplay_inactive},
    settings::UserSettings,
};

/// Intention du joueur pour la frame courante.
#[derive(Resource, Debug, Default)]
pub struct PlayerIntent {
    /// Avant (+) / arrière (-), dans `[-1, 1]`.
    pub move_forward: f32,
    /// Droite (+) / gauche (-), dans `[-1, 1]`.
    pub move_right: f32,
    pub jump: bool,
    pub crouch: bool,
    pub sprint: bool,
    /// Rotation demandée pour cette frame, en degrés (x = lacet, y = tangage).
    pub look_degrees: Vec2,
    pub fire_held: bool,
    pub fire_pressed: bool,
    /// Visée (clic droit maintenu) : FOV réduit, dispersion et sensibilité réduites.
    pub aiming: bool,
    pub reload_pressed: bool,
    /// Emplacement d'arme demandé (0 à 3) via les touches 1 à 4.
    pub weapon_slot: Option<usize>,
}

impl PlayerIntent {
    /// Efface toutes les entrées (utilisé hors partie et en pause).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Multiplicateur de sensibilité de la souris en visée (ADS).
pub const AIM_SENSITIVITY_SCALE: f32 = 0.7;

/// Mémorise l'état demandé du verrouillage souris pour n'écrire
/// `CursorOptions` que lors d'un changement.
#[derive(Resource, Default)]
struct CursorLock {
    locked: bool,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerIntent>()
            .init_resource::<CursorLock>()
            .add_systems(Update, gather_gameplay_input.run_if(gameplay_active))
            .add_systems(Update, clear_intent_when_inactive.run_if(gameplay_inactive))
            .add_systems(Update, (toggle_pause, update_cursor_grab).chain());
    }
}

fn gather_gameplay_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    settings: Res<UserSettings>,
    mut intent: ResMut<PlayerIntent>,
) {
    let mut forward = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward -= 1.0;
    }

    let mut right = 0.0;
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        right += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        right -= 1.0;
    }

    let invert = if settings.invert_y { -1.0 } else { 1.0 };
    let aiming = mouse.pressed(MouseButton::Right);
    let sensitivity = settings.mouse_sensitivity * if aiming { AIM_SENSITIVITY_SCALE } else { 1.0 };

    *intent = PlayerIntent {
        move_forward: forward,
        move_right: right,
        jump: keys.pressed(KeyCode::Space),
        crouch: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::KeyC),
        sprint: keys.pressed(KeyCode::ShiftLeft),
        look_degrees: Vec2::new(motion.delta.x, motion.delta.y * invert) * sensitivity,
        fire_held: mouse.pressed(MouseButton::Left),
        fire_pressed: mouse.just_pressed(MouseButton::Left),
        aiming,
        reload_pressed: keys.just_pressed(KeyCode::KeyR),
        weapon_slot: if keys.just_pressed(KeyCode::Digit1) {
            Some(0)
        } else if keys.just_pressed(KeyCode::Digit2) {
            Some(1)
        } else if keys.just_pressed(KeyCode::Digit3) {
            Some(2)
        } else if keys.just_pressed(KeyCode::Digit4) {
            Some(3)
        } else {
            None
        },
    };
}

fn clear_intent_when_inactive(mut intent: ResMut<PlayerIntent>) {
    intent.clear();
}

fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    game_over: Res<GameOver>,
    mut paused: ResMut<Paused>,
) {
    if *state.get() == AppState::Playing && !game_over.0 && keys.just_pressed(KeyCode::Escape) {
        paused.0 = !paused.0;
    }
}

fn update_cursor_grab(
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    game_over: Res<GameOver>,
    mut lock: ResMut<CursorLock>,
    mut cursor: Single<&mut CursorOptions>,
) {
    let want_lock = *state.get() == AppState::Playing && !paused.0 && !game_over.0;
    if lock.locked == want_lock {
        return;
    }
    lock.locked = want_lock;
    cursor.visible = !want_lock;
    cursor.grab_mode = if want_lock {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
}
