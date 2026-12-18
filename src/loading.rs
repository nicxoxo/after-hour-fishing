//! Reports loading to the web page, so the hourglass preloader in `index.html`
//! follows the game: the share of tracked assets loaded, then "ready" once the
//! scene has been drawn. On native builds the reports do nothing.
//!
//! Plugins register what the first view needs with [`LoadingAssets::track`].

use bevy::{prelude::*, world_serialization::WorldInstanceReady};

/// Frames to draw after everything has loaded and spawned before reporting
/// ready. On WebGL2 the first frames with the models compile their shaders,
/// which blocks the page, so the preloader stays up until that is over.
const READY_FRAMES: u32 = 3;

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadingAssets>()
            .init_resource::<LoadingReport>()
            .add_observer(mark_instance_ready)
            .add_systems(
                Last,
                report.run_if(|report: Res<LoadingReport>| !report.done),
            );
    }
}

/// Assets the first view needs; the preloader waits for all of them.
#[derive(Resource, Default)]
pub struct LoadingAssets(Vec<UntypedHandle>);

impl LoadingAssets {
    pub fn track(&mut self, handle: impl Into<UntypedHandle>) {
        self.0.push(handle.into());
    }
}

#[derive(Resource, Default)]
struct LoadingReport {
    progress: Option<f32>,
    frames_ready: u32,
    done: bool,
}

/// Marks a spawned model (glTF scene) whose entities exist.
#[derive(Component)]
struct InstanceReady;

fn mark_instance_ready(ready: On<WorldInstanceReady>, mut commands: Commands) {
    commands.entity(ready.entity).insert(InstanceReady);
}

fn report(
    assets: Res<LoadingAssets>,
    asset_server: Res<AssetServer>,
    spawning: Query<(), (With<WorldAssetRoot>, Without<InstanceReady>)>,
    mut report: ResMut<LoadingReport>,
) {
    let loaded = assets
        .0
        .iter()
        .filter(|handle| asset_server.is_loaded_with_dependencies(handle.id()))
        .count();
    let progress = loaded as f32 / assets.0.len().max(1) as f32;
    if report.progress != Some(progress) {
        page::set_asset_progress(progress);
        report.progress = Some(progress);
    }

    // A model can still be waiting to spawn for a frame after its file loads,
    // so start counting again whenever something is pending.
    if loaded == assets.0.len() && spawning.is_empty() {
        report.frames_ready += 1;
    } else {
        report.frames_ready = 0;
    }
    if report.frames_ready >= READY_FRAMES {
        page::finish();
        report.done = true;
    }
}

/// Calls into `window.preloader` (see `index.html`). Errors are ignored: without
/// the preloader there is nothing to report to.
#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = preloader, js_name = setAssetProgress, catch)]
        fn set_asset_progress_js(progress: f32) -> Result<(), JsValue>;
        #[wasm_bindgen(js_namespace = preloader, js_name = finish, catch)]
        fn finish_js() -> Result<(), JsValue>;
    }

    pub fn set_asset_progress(progress: f32) {
        let _ = set_asset_progress_js(progress);
    }

    pub fn finish() {
        let _ = finish_js();
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn set_asset_progress(_progress: f32) {}
    pub fn finish() {}
}
