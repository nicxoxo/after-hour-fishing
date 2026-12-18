//! Native-only helper for checking the scene without watching the window:
//! `PORTFOLIO_SCREENSHOT=shot.png cargo run` saves a screenshot after a few
//! seconds (so assets have loaded and animations are playing) and exits.

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

const DELAY_SECS: f32 = 4.0;
const ENV_VAR: &str = "PORTFOLIO_SCREENSHOT";
const SECTION_ENV_VAR: &str = "PORTFOLIO_SCREENSHOT_SECTION";

pub struct ScreenshotPlugin;

impl Plugin for ScreenshotPlugin {
    fn build(&self, app: &mut App) {
        if let Some(path) = std::env::var_os(ENV_VAR) {
            app.insert_resource(ScreenshotRequest {
                path: path.into(),
                taken_at: None,
            })
            .add_systems(Startup, skip_welcome)
            .add_systems(Update, take_screenshot);
        }
    }
}

/// With a screenshot requested, start in the fishing view: the welcome overlay
/// would dim the scene being checked. `PORTFOLIO_SCREENSHOT_SECTION` (1-4) also
/// fishes up that section, to check the panel.
fn skip_welcome(
    mut state: ResMut<crate::game::GameState>,
    mut pending: ResMut<crate::game::PendingCatch>,
    mut selection: ResMut<crate::game::Selection>,
) {
    *state = crate::game::GameState::Fishing;
    if let Ok(value) = std::env::var(SECTION_ENV_VAR)
        && let Ok(number) = value.parse::<usize>()
    {
        let index = number
            .saturating_sub(1)
            .min(crate::sections::SECTIONS.len() - 1);
        selection.0 = index;
        pending.0 = Some(crate::sections::SECTIONS[index]);
    }
}

#[derive(Resource)]
struct ScreenshotRequest {
    path: PathBuf,
    taken_at: Option<f32>,
}

fn take_screenshot(
    mut commands: Commands,
    time: Res<Time>,
    mut request: ResMut<ScreenshotRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = time.elapsed_secs();
    match request.taken_at {
        None if now >= DELAY_SECS => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(request.path.clone()));
            request.taken_at = Some(now);
        }
        // Give the capture a moment to be written before exiting.
        Some(taken_at) if now - taken_at > 1.0 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
