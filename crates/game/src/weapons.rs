//! Armes : inventaire, tir, changement d'arme et vue de l'arme (GLB ou cubes).
//!
//! La logique de tir (chargeur, cadence, rechargement) vit dans
//! `ironwake_core::weapon`. Ce module la pilote avec `PlayerIntent`, calcule
//! les directions des projectiles (dispersion) et émet `ShotsFired`.
//! Vue d'arme : les quatre armes affichent leur modèle GLB converti (repli
//! sur des cubes si le fichier manque ; un échec est mémorisé pour ne pas
//! relancer le chargement).

use std::{collections::HashSet, f32::consts::FRAC_PI_2};

use bevy::{asset::LoadState, gltf::GltfLoaderSettings, image::ImageSamplerDescriptor, prelude::*};
use ironwake_core::{TriggerState, WeaponEvent, WeaponId, WeaponSpec, arsenal::Arsenal, rng::Rng};

use crate::{
    app_state::{AppState, gameplay_active},
    assets::WeaponCatalogue,
    camera::PlayerCamera,
    combat::ShotsFired,
    input::PlayerIntent,
    level::retro_material,
    player::{MoveSpeedScale, Player},
    stats::RunStats,
};

/// Position de la vue d'arme par rapport à la caméra (espace caméra).
const VIEWMODEL_OFFSET: Vec3 = Vec3::new(0.22, -0.17, -0.28);
/// Position de la vue d'arme en visée (ADS) : ramenée vers le centre de l'écran.
const AIM_VIEWMODEL_OFFSET: Vec3 = Vec3::new(0.0, -0.125, -0.24);
/// Vitesse de recentrage de la vue d'arme en visée (décroissance exponentielle / s).
const VIEWMODEL_AIM_LERP_PER_SEC: f32 = 14.0;

/// Modèle GLB du pistolet, relatif à la racine des assets (`Assets/`).
const PISTOL_VIEWMODEL_GLB: &str = "game/models/weapons/pistol_01.glb";
/// Modèle GLB du fusil.
const RIFLE_VIEWMODEL_GLB: &str = "game/models/weapons/rifle_01.glb";
/// Décalage du pistolet GLB sous la racine de la vue d'arme.
///
/// Le modèle converti mesure 0,224 m de long : canon vers +X, haut vers +Y,
/// origine au bas de la poignée. `muzzle_plus_x_rotation()` le pointe vers -Z
/// (l'avant de la caméra) ; ce décalage aligne le haut de l'arme et la bouche
/// sur ceux de la vue d'arme en cubes. Valeur mesurée sur la boîte englobante
/// du GLB, à régler au playtest.
const PISTOL_GLB_OFFSET: Vec3 = Vec3::new(0.0, -0.077, 0.012);
/// Décalage du fusil GLB (0,83 m de long, mêmes axes, même origine).
const RIFLE_GLB_OFFSET: Vec3 = Vec3::new(0.0, -0.207, 0.019);
/// Modèle GLB de la SMG.
const SMG_VIEWMODEL_GLB: &str = "game/models/weapons/smg_01.glb";
/// Modèle GLB du fusil à pompe.
const SHOTGUN_VIEWMODEL_GLB: &str = "game/models/weapons/shotgun_01.glb";
/// Décalage de la SMG GLB (0,72 m de long, canon vers +X, haut vers +Y,
/// origine au niveau de l'armature, 0,22 m sous le haut du modèle).
///
/// Le haut du modèle et la bouche tombent sur ceux de la vue d'arme en cubes.
/// Valeur mesurée sur la boîte englobante du GLB, à régler au playtest.
const SMG_GLB_OFFSET: Vec3 = Vec3::new(0.0, -0.179, -0.035);
/// Décalage du fusil à pompe GLB (0,94 m de long, 0,17 m de haut, canon vers
/// -X : rotation inverse `muzzle_minus_x_rotation()`).
///
/// Même règle : haut du modèle et bouche alignés sur la vue d'arme en cubes ;
/// valeur mesurée sur la boîte englobante du GLB, à régler au playtest.
const SHOTGUN_GLB_OFFSET: Vec3 = Vec3::new(0.0, -0.060, 0.055);
/// Rotation qui amène le canon des modèles orientés vers +X (pistolet,
/// fusil, SMG) vers l'avant de la caméra (-Z).
fn muzzle_plus_x_rotation() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2)
}

/// Rotation du fusil à pompe, dont le canon pointe vers -X dans son GLB.
fn muzzle_minus_x_rotation() -> Quat {
    Quat::from_rotation_y(-FRAC_PI_2)
}

/// Arsenal et générateur aléatoire du joueur.
#[derive(Component, Debug)]
pub struct WeaponLoadout {
    pub arsenal: Arsenal,
    rng: Rng,
}

impl WeaponLoadout {
    /// Arsenal complet, armes dans l'ordre des emplacements, graine fixe.
    pub fn new(specs: &[WeaponSpec]) -> Self {
        Self {
            arsenal: Arsenal::new(specs),
            rng: Rng::new(0x1_5EED_CAFE),
        }
    }
}

/// Arme actuellement équipée (pour reconstruire la vue d'arme et la vitesse).
#[derive(Resource, Debug)]
pub struct EquippedWeapon {
    pub id: WeaponId,
    dirty: bool,
}

/// Marqueur de la racine de la vue d'arme (enfant de la caméra).
#[derive(Component)]
struct Viewmodel;

/// Élément de la vue d'arme en cubes : affiché en attendant le chargement du
/// GLB, et repli définitif si le fichier manque ou est illisible.
#[derive(Component)]
struct CubeViewmodel;

/// Vue d'arme qui doit céder la place à son modèle GLB dès qu'il est chargé.
/// Les cubes restent affichés en attendant ; si le fichier manque ou est
/// illisible, ils restent définitivement (repli) et le chemin rejoint
/// `FailedViewmodelGlbs`.
#[derive(Component)]
struct PendingGlbViewmodel {
    handle: Handle<WorldAsset>,
    path: &'static str,
    offset: Vec3,
    rotation: Quat,
}

/// GLB de vue d'arme dont le chargement a échoué (chemin relatif à `Assets/`).
///
/// Un chemin mémorisé n'est plus redemandé au serveur d'assets : un
/// rééquipement ne relance pas le chargement et ne rejournalise pas
/// l'avertissement ; les cubes restent le repli de l'arme.
#[derive(Resource, Debug, Default)]
struct FailedViewmodelGlbs {
    paths: HashSet<&'static str>,
}

/// Modèle GLB d'une vue d'arme et son placement sous la racine `Viewmodel`.
struct GlbViewmodelSpec {
    path: &'static str,
    offset: Vec3,
    rotation: Quat,
}

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EquippedWeapon {
            id: WeaponId::Pistol,
            dirty: false,
        })
        .init_resource::<FailedViewmodelGlbs>()
        .add_systems(OnEnter(AppState::Playing), equip_starting_weapon)
        .add_systems(
            Update,
            (
                switch_weapon,
                sync_viewmodel,
                apply_glb_viewmodel,
                animate_viewmodel,
                tick_weapons,
            )
                .chain()
                .run_if(gameplay_active),
        );
    }
}

/// À chaque entrée en jeu, on repart sur le pistolet.
fn equip_starting_weapon(mut equipped: ResMut<EquippedWeapon>) {
    equipped.id = WeaponId::Pistol;
    equipped.dirty = true;
}

/// Touches 1 à 4 : change l'emplacement actif de l'arsenal.
fn switch_weapon(
    intent: Res<PlayerIntent>,
    mut players: Query<&mut WeaponLoadout, With<Player>>,
    mut equipped: ResMut<EquippedWeapon>,
) {
    let Some(slot) = intent.weapon_slot else {
        return;
    };
    for mut loadout in &mut players {
        if loadout.arsenal.switch_to(slot) {
            equipped.id = WeaponId::ALL[slot];
            equipped.dirty = true;
        }
    }
}

/// Modèle GLB et placement sous la racine `Viewmodel` pour chaque arme.
fn glb_viewmodel_spec(weapon: WeaponId) -> GlbViewmodelSpec {
    match weapon {
        WeaponId::Pistol => GlbViewmodelSpec {
            path: PISTOL_VIEWMODEL_GLB,
            offset: PISTOL_GLB_OFFSET,
            rotation: muzzle_plus_x_rotation(),
        },
        WeaponId::Rifle => GlbViewmodelSpec {
            path: RIFLE_VIEWMODEL_GLB,
            offset: RIFLE_GLB_OFFSET,
            rotation: muzzle_plus_x_rotation(),
        },
        WeaponId::Smg => GlbViewmodelSpec {
            path: SMG_VIEWMODEL_GLB,
            offset: SMG_GLB_OFFSET,
            rotation: muzzle_plus_x_rotation(),
        },
        // Le canon du fusil à pompe pointe vers -X dans son GLB.
        WeaponId::Shotgun => GlbViewmodelSpec {
            path: SHOTGUN_VIEWMODEL_GLB,
            offset: SHOTGUN_GLB_OFFSET,
            rotation: muzzle_minus_x_rotation(),
        },
    }
}

/// Reconstruit la vue d'arme et applique le multiplicateur de vitesse de l'arme.
#[allow(clippy::too_many_arguments)]
fn sync_viewmodel(
    mut equipped: ResMut<EquippedWeapon>,
    catalogue: Res<WeaponCatalogue>,
    camera: Single<Entity, With<PlayerCamera>>,
    viewmodels: Query<Entity, With<Viewmodel>>,
    mut scales: Query<&mut MoveSpeedScale, With<Player>>,
    asset_server: Res<AssetServer>,
    failed_glbs: Res<FailedViewmodelGlbs>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !equipped.dirty {
        return;
    }
    equipped.dirty = false;

    let spec = catalogue.get(equipped.id);
    for mut scale in &mut scales {
        scale.0 = spec.move_speed_mult;
    }
    for entity in &viewmodels {
        commands.entity(entity).despawn();
    }
    let root = spawn_viewmodel(
        &mut commands,
        &mut meshes,
        &mut materials,
        *camera,
        equipped.id,
    );
    // Demander la scène GLB de l'arme. `apply_glb_viewmodel` remplace les cubes
    // dès qu'elle est chargée ; si le fichier a déjà échoué ou si le chargement
    // échoue, les cubes restent.
    let glb = glb_viewmodel_spec(equipped.id);
    // GLB déjà en échec : ne pas redemander le chargement, les cubes restent.
    if failed_glbs.paths.contains(glb.path) {
        return;
    }
    // Sampler nearest forcé : le GLB déclare un sampler linéaire, la vue d'arme
    // garde ainsi le filtrage rétro du pack.
    let handle: Handle<WorldAsset> = asset_server
        .load_builder()
        .with_settings(|settings: &mut GltfLoaderSettings| {
            settings.override_sampler = true;
            settings.default_sampler = Some(ImageSamplerDescriptor::nearest());
        })
        .load(GltfAssetLabel::Scene(0).from_asset(glb.path));
    commands.entity(root).insert(PendingGlbViewmodel {
        handle,
        path: glb.path,
        offset: glb.offset,
        rotation: glb.rotation,
    });
}

/// Remplace les cubes de la vue d'arme par le modèle GLB dès que la scène est
/// chargée ; si le fichier manque ou est illisible, les cubes restent affichés,
/// l'échec est mémorisé dans `FailedViewmodelGlbs` et un avertissement est
/// journalisé une seule fois.
fn apply_glb_viewmodel(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut failed_glbs: ResMut<FailedViewmodelGlbs>,
    mut roots: Query<(Entity, &PendingGlbViewmodel, &Children), With<Viewmodel>>,
    cubes: Query<(), With<CubeViewmodel>>,
) {
    for (root, pending, children) in &mut roots {
        let id = pending.handle.id();
        if asset_server.is_loaded(id) {
            for &child in children {
                if cubes.contains(child) {
                    commands.entity(child).despawn();
                }
            }
            commands.spawn((
                WorldAssetRoot(pending.handle.clone()),
                Transform::from_translation(pending.offset).with_rotation(pending.rotation),
                ChildOf(root),
                Name::new("Vue d'arme (GLB)"),
            ));
            commands.entity(root).remove::<PendingGlbViewmodel>();
        } else if matches!(asset_server.load_state(id), LoadState::Failed(_)) {
            warn!(
                "Vue d'arme GLB indisponible (« {} ») : repli sur les cubes.",
                pending.path
            );
            failed_glbs.paths.insert(pending.path);
            commands.entity(root).remove::<PendingGlbViewmodel>();
        }
    }
}

/// Recentre (ou replace) la vue d'arme selon la visée : glissement doux vers
/// la position « ADS » quand le clic droit est maintenu.
fn animate_viewmodel(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    mut viewmodels: Query<&mut Transform, With<Viewmodel>>,
) {
    let target = if intent.aiming {
        AIM_VIEWMODEL_OFFSET
    } else {
        VIEWMODEL_OFFSET
    };
    let blend = 1.0 - (-VIEWMODEL_AIM_LERP_PER_SEC * time.delta_secs()).exp();
    for mut transform in &mut viewmodels {
        transform.translation = transform.translation.lerp(target, blend);
    }
}

/// Avance la machine à états de l'arme active et émet les tirs.
fn tick_weapons(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    catalogue: Res<WeaponCatalogue>,
    camera: Single<&GlobalTransform, With<PlayerCamera>>,
    mut players: Query<(&mut WeaponLoadout, &mut Player)>,
    mut shots: MessageWriter<ShotsFired>,
    mut stats: ResMut<RunStats>,
) {
    let dt = time.delta_secs().min(0.1);
    let trigger = TriggerState {
        held: intent.fire_held,
        pressed: intent.fire_pressed,
        reload_pressed: intent.reload_pressed,
    };
    let camera_transform = *camera;

    for (mut loadout, mut player) in &mut players {
        let index = loadout.arsenal.current_index();
        let id = WeaponId::ALL[index];
        let spec = catalogue.get(id);
        let events = loadout.arsenal.current_mut().tick(dt, trigger, spec);

        for event in events {
            match event {
                WeaponEvent::Fired => {
                    stats.pellets_fired = stats
                        .pellets_fired
                        .saturating_add(spec.pellets.max(1) as u32);
                    let rotation = camera_transform.rotation();
                    let forward = rotation * -Vec3::Z;
                    let right = rotation * Vec3::X;
                    let up = rotation * Vec3::Y;
                    // La visée (clic droit) resserre le cône de dispersion.
                    let spread_rad = spec.spread_for_aim(intent.aiming).to_radians();
                    let directions = (0..spec.pellets.max(1))
                        .map(|_| spread_direction(forward, right, up, spread_rad, &mut loadout.rng))
                        .collect();

                    shots.write(ShotsFired {
                        weapon: id,
                        origin: camera_transform.translation(),
                        directions,
                    });
                    player.recoil_pitch += spec.recoil_pitch_deg.to_radians();
                }
                WeaponEvent::DryFire => {
                    debug!("Culasse vide ({id})");
                }
                WeaponEvent::ReloadStarted { .. } | WeaponEvent::ReloadFinished { .. } => {}
            }
        }
    }
}

/// Direction d'un projectile dans un cône de demi-angle `spread_rad`.
fn spread_direction(forward: Vec3, right: Vec3, up: Vec3, spread_rad: f32, rng: &mut Rng) -> Vec3 {
    if spread_rad <= 0.0 {
        return forward;
    }
    let (x, y) = rng.unit_disc();
    let radius = spread_rad.tan();
    (forward + right * (x * radius) + up * (y * radius)).normalize_or_zero()
}

struct ViewmodelPart {
    offset: Vec3,
    size: Vec3,
    accent: bool,
    tilt_x: f32,
}

/// Crée la vue d'arme procédurale (cubes) sous la caméra et renvoie sa racine.
/// Ces cubes restent affichés en attendant le GLB, ou en repli s'il manque.
fn spawn_viewmodel(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    camera: Entity,
    weapon: WeaponId,
) -> Entity {
    let accent_color = match weapon {
        WeaponId::Pistol => Color::srgb(0.20, 0.70, 0.82),
        WeaponId::Rifle => Color::srgb(0.35, 0.76, 0.36),
        WeaponId::Smg => Color::srgb(0.92, 0.76, 0.20),
        WeaponId::Shotgun => Color::srgb(0.90, 0.35, 0.20),
    };
    let metal_color = Color::srgb(0.14, 0.15, 0.18);
    let metal = materials.add(retro_material(metal_color));
    let accent = materials.add(retro_material(accent_color));

    let parts: &[ViewmodelPart] = match weapon {
        WeaponId::Pistol => &[
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.0, 0.0),
                size: Vec3::new(0.055, 0.075, 0.24),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.045, -0.02),
                size: Vec3::new(0.05, 0.035, 0.26),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.085, 0.085),
                size: Vec3::new(0.05, 0.13, 0.07),
                accent: false,
                tilt_x: 0.25,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.0, -0.15),
                size: Vec3::new(0.028, 0.028, 0.06),
                accent: true,
                tilt_x: 0.0,
            },
        ],
        WeaponId::Rifle => &[
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.0, 0.0),
                size: Vec3::new(0.06, 0.085, 0.60),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.005, -0.36),
                size: Vec3::new(0.055, 0.07, 0.24),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.015, -0.55),
                size: Vec3::new(0.028, 0.028, 0.22),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.115, -0.08),
                size: Vec3::new(0.04, 0.16, 0.075),
                accent: true,
                tilt_x: -0.2,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.02, 0.38),
                size: Vec3::new(0.05, 0.09, 0.20),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.09, 0.10),
                size: Vec3::new(0.045, 0.11, 0.06),
                accent: false,
                tilt_x: 0.3,
            },
        ],
        WeaponId::Smg => &[
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.0, 0.0),
                size: Vec3::new(0.06, 0.085, 0.34),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.005, -0.23),
                size: Vec3::new(0.05, 0.06, 0.16),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.01, -0.35),
                size: Vec3::new(0.028, 0.028, 0.10),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.14, -0.03),
                size: Vec3::new(0.04, 0.22, 0.06),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.01, 0.24),
                size: Vec3::new(0.04, 0.07, 0.16),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.085, 0.09),
                size: Vec3::new(0.045, 0.11, 0.06),
                accent: false,
                tilt_x: 0.3,
            },
        ],
        WeaponId::Shotgun => &[
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.0, 0.0),
                size: Vec3::new(0.065, 0.09, 0.58),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, 0.03, -0.42),
                size: Vec3::new(0.045, 0.045, 0.34),
                accent: false,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.045, -0.34),
                size: Vec3::new(0.07, 0.06, 0.16),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.02, 0.40),
                size: Vec3::new(0.055, 0.11, 0.24),
                accent: true,
                tilt_x: 0.0,
            },
            ViewmodelPart {
                offset: Vec3::new(0.0, -0.085, 0.10),
                size: Vec3::new(0.045, 0.11, 0.06),
                accent: false,
                tilt_x: 0.3,
            },
        ],
    };

    let root = commands
        .spawn((
            Viewmodel,
            Transform::from_translation(VIEWMODEL_OFFSET),
            Visibility::default(),
            ChildOf(camera),
            Name::new("Vue d'arme"),
        ))
        .id();

    for part in parts {
        let mesh = meshes.add(Cuboid::new(part.size.x, part.size.y, part.size.z));
        let material = if part.accent {
            accent.clone()
        } else {
            metal.clone()
        };
        let mut transform = Transform::from_translation(part.offset);
        if part.tilt_x != 0.0 {
            transform.rotation = Quat::from_rotation_x(part.tilt_x);
        }
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            transform,
            CubeViewmodel,
            ChildOf(root),
        ));
    }
    root
}
