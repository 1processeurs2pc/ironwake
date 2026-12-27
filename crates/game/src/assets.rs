//! Chargement des données de jeu et catalogue d'armes.
//!
//! Chaque arme est décrite par un fichier `Assets/game/data/weapons/<id>.weapon.ron`,
//! chargé comme asset Bevy (rechargement à chaud possible en développement).
//! Si un fichier manque ou est invalide, le catalogue conserve les valeurs de
//! repli de `ironwake_core::catalogue`.

use std::collections::HashMap;

use bevy::{
    asset::{AssetEvent, AssetLoader, LoadContext, LoadState, io::Reader},
    prelude::*,
    reflect::TypePath,
};
use ironwake_core::{WeaponId, WeaponSpec, builtin_specs};

use crate::app_state::AppState;

/// Dossier des données d'armes, relatif à la racine des assets (`Assets/`).
pub const WEAPON_DATA_DIR: &str = "game/data/weapons";

/// Délai maximal passé dans l'état `Loading` avant de continuer avec le repli.
pub const LOADING_TIMEOUT_SECS: f32 = 5.0;

/// Contenu d'un fichier `*.weapon.ron`.
#[derive(Asset, TypePath, Debug)]
pub struct WeaponAsset(pub WeaponSpec);

/// Chargeur Bevy pour l'extension composée `weapon.ron`.
#[derive(Default, TypePath)]
pub struct WeaponAssetLoader;

/// Erreurs possibles du chargeur d'arme.
#[derive(Debug)]
pub enum WeaponAssetLoaderError {
    Io(std::io::Error),
    Ron(ron::error::SpannedError),
}

impl std::fmt::Display for WeaponAssetLoaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "lecture impossible : {error}"),
            Self::Ron(error) => write!(f, "RON invalide : {error}"),
        }
    }
}

impl std::error::Error for WeaponAssetLoaderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Ron(error) => Some(error),
        }
    }
}

impl From<std::io::Error> for WeaponAssetLoaderError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ron::error::SpannedError> for WeaponAssetLoaderError {
    fn from(error: ron::error::SpannedError) -> Self {
        Self::Ron(error)
    }
}

impl AssetLoader for WeaponAssetLoader {
    type Asset = WeaponAsset;
    type Settings = ();
    type Error = WeaponAssetLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let spec: WeaponSpec = ron::de::from_bytes(&bytes)?;
        Ok(WeaponAsset(spec))
    }

    fn extensions(&self) -> &[&str] {
        &["weapon.ron"]
    }
}

/// Catalogue des caractéristiques d'armes utilisé par la simulation.
#[derive(Resource, Debug)]
pub struct WeaponCatalogue {
    specs: HashMap<WeaponId, WeaponSpec>,
}

impl WeaponCatalogue {
    /// Catalogue de repli complet (les 4 armes de `ironwake_core`).
    pub fn builtin() -> Self {
        Self {
            specs: builtin_specs()
                .into_iter()
                .map(|spec| (spec.id, spec))
                .collect(),
        }
    }

    /// Caractéristiques d'une arme. Chaque `WeaponId` a toujours une entrée.
    pub fn get(&self, id: WeaponId) -> &WeaponSpec {
        self.specs
            .get(&id)
            .expect("le catalogue contient toujours les 4 armes")
    }

    /// Remplace (ou ajoute) les caractéristiques d'une arme.
    pub fn insert(&mut self, spec: WeaponSpec) {
        self.specs.insert(spec.id, spec);
    }

    /// Les 4 armes dans l'ordre des emplacements (1 à 4).
    pub fn ordered_specs(&self) -> Vec<WeaponSpec> {
        WeaponId::ALL
            .iter()
            .map(|id| self.get(*id).clone())
            .collect()
    }
}

impl Default for WeaponCatalogue {
    fn default() -> Self {
        Self::builtin()
    }
}

/// Handles des fichiers d'armes demandés au démarrage.
#[derive(Resource, Default)]
pub struct WeaponDataHandles {
    entries: Vec<(WeaponId, Handle<WeaponAsset>)>,
}

/// Chronomètre de sécurité de l'état `Loading`.
#[derive(Resource)]
struct LoadingDeadline(Timer);

pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<WeaponAsset>()
            .init_asset_loader::<WeaponAssetLoader>()
            .init_resource::<WeaponCatalogue>()
            .init_resource::<WeaponDataHandles>()
            .add_systems(Startup, request_weapon_data)
            .add_systems(OnEnter(AppState::Loading), begin_loading)
            .add_systems(Update, finish_loading.run_if(in_state(AppState::Loading)))
            // Rechargement à chaud : modifier un `*.weapon.ron` met à jour le
            // catalogue immédiatement. Les valeurs de tir (dégâts, cadence,
            // dispersion, portée) changent dès la frame suivante ; les chargeurs
            // et réserves en cours sont conservés tels quels (le compteur du HUD
            // peut alors dépasser le nouveau `magazine_size`).
            .add_systems(Update, apply_hot_reloaded_weapon_data);
    }
}

fn request_weapon_data(asset_server: Res<AssetServer>, mut handles: ResMut<WeaponDataHandles>) {
    handles.entries.clear();
    for id in WeaponId::ALL {
        let path = format!("{WEAPON_DATA_DIR}/{}.weapon.ron", id.as_str());
        let handle: Handle<WeaponAsset> = asset_server.load(path);
        handles.entries.push((id, handle));
    }
}

fn begin_loading(mut commands: Commands) {
    commands.insert_resource(LoadingDeadline(Timer::from_seconds(
        LOADING_TIMEOUT_SECS,
        TimerMode::Once,
    )));
}

fn finish_loading(
    time: Res<Time>,
    mut deadline: ResMut<LoadingDeadline>,
    asset_server: Res<AssetServer>,
    handles: Res<WeaponDataHandles>,
    assets: Res<Assets<WeaponAsset>>,
    mut catalogue: ResMut<WeaponCatalogue>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    deadline.0.tick(time.delta());

    let all_resolved = handles.entries.iter().all(|(_, handle)| {
        let id = handle.id();
        asset_server.is_loaded(id) || matches!(asset_server.load_state(id), LoadState::Failed(_))
    });
    if !all_resolved && !deadline.0.is_finished() {
        return;
    }

    for (weapon_id, handle) in &handles.entries {
        match assets.get(handle.id()) {
            Some(asset) => catalogue.insert(asset.0.clone()),
            None => warn!(
                "Données de l'arme « {weapon_id} » indisponibles : \
                 repli sur les valeurs intégrées."
            ),
        }
    }
    next_state.set(AppState::Playing);
}

/// Applique les données d'arme chargées ou modifiées à chaud au catalogue.
///
/// `Added` et `LoadedWithDependencies` accompagnent le chargement initial ;
/// `Modified` signale une modification du fichier pendant l'exécution
/// (surveillance de fichiers de Bevy) : le catalogue est alors mis à jour et
/// un message est journalisé.
fn apply_hot_reloaded_weapon_data(
    mut events: MessageReader<AssetEvent<WeaponAsset>>,
    handles: Res<WeaponDataHandles>,
    assets: Res<Assets<WeaponAsset>>,
    mut catalogue: ResMut<WeaponCatalogue>,
) {
    for event in events.read() {
        let (id, modified) = match event {
            AssetEvent::Modified { id } => (*id, true),
            AssetEvent::Added { id } | AssetEvent::LoadedWithDependencies { id } => (*id, false),
            _ => continue,
        };
        let Some((weapon_id, _)) = handles.entries.iter().find(|(_, handle)| handle.id() == id)
        else {
            continue;
        };
        let Some(asset) = assets.get(id) else {
            continue;
        };
        catalogue.insert(asset.0.clone());
        if modified {
            info!("Données de l'arme « {weapon_id} » rechargées à chaud.");
        }
    }
}
