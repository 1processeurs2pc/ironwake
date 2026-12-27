use bevy::{
    asset::AssetPlugin,
    prelude::*,
    window::{PresentMode, WindowResolution},
};
use ironwake::IronwakePlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "IRONWAKE".into(),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                // Look rétro : toutes les textures sont échantillonnées au plus proche voisin.
                .set(ImagePlugin::default_nearest())
                // Les assets du jeu vivent dans `Assets/` à la racine du workspace.
                // Les sources brutes (RetroWeaponsPack, BlockoutAssets) y cohabitent
                // avec les assets convertis sous `Assets/game/`.
                .set(AssetPlugin {
                    file_path: "Assets".into(),
                    ..default()
                }),
        )
        .add_plugins(IronwakePlugin)
        .run();
}
