mod atmosphere;
mod beach;
mod content;
mod decor;
mod fisherman;
mod game;
mod loading;
mod palette;
mod scene;
mod sea;
mod sections;
mod sky;
mod util;
mod welcome;

#[cfg(not(target_arch = "wasm32"))]
mod screenshot;

use bevy::{asset::AssetMetaCheck, prelude::*};

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Portfolio".into(),
                    // On the web, render into the <canvas id="game"> in index.html
                    // and let it follow the size of its parent element.
                    canvas: Some("#game".into()),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                // There are no .meta files. On the web, looking for them costs a request
                // per asset, and the dev server answers missing files with index.html.
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
    )
    .add_plugins((
        loading::LoadingPlugin,
        scene::ScenePlugin,
        sky::SkyPlugin,
        atmosphere::AtmospherePlugin,
        beach::BeachPlugin,
        decor::DecorPlugin,
        sea::SeaPlugin,
        fisherman::FishermanPlugin,
        game::GamePlugin,
        welcome::WelcomePlugin,
    ));

    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(screenshot::ScreenshotPlugin);

    app.run();
}
