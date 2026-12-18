//! Static parts of the scene: camera, lights, sky and the sun. The sand and the
//! water are in `beach.rs`.

use bevy::{
    gltf::GltfAssetLabel,
    light::NotShadowCaster,
    prelude::*,
    render::view::{DebandDither, Tonemapping},
    world_serialization::WorldInstanceReady,
};

use crate::{loading::LoadingAssets, palette};

/// Fixed third-person camera, close behind the fisherman (who stands at the
/// origin facing +Z) and to his left, looking past his right shoulder so he sits
/// right of center with open water in front of the rod.
const CAMERA_POSITION: Vec3 = Vec3::new(1.8, 2.2, -4.5);
const CAMERA_TARGET: Vec3 = Vec3::new(0.6, 0.6, 6.0);

/// The sun sits far out over the water, in the top-left corner of the view.
const SUN_POSITION: Vec3 = Vec3::new(22.5, 6.5, 54.0);
const SUN_SCALE: f32 = 2.5;
/// The sun bobs gently up and down: height of the swing above and below
/// `SUN_POSITION`, in metres, and seconds per full cycle.
const SUN_BOB_HEIGHT: f32 = 0.6;
const SUN_BOB_PERIOD: f32 = 6.0;

/// Light levels balanced so a lit, upward-facing surface shows its palette
/// color as given (tonemapping is off). Shadowed areas get only the ambient part.
const SUN_ILLUMINANCE: f32 = 3_330.0;
const AMBIENT_BRIGHTNESS: f32 = 130.0;

pub struct ScenePlugin;

/// Transform of the fixed camera. Shared with `game.rs`, which places the
/// caught object relative to it.
pub fn camera_transform() -> Transform {
    Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_TARGET, Vec3::Y)
}

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(palette::SKY))
            .insert_resource(GlobalAmbientLight {
                brightness: AMBIENT_BRIGHTNESS,
                ..default()
            })
            .add_systems(Startup, setup)
            .add_systems(Update, bob_sun);
    }
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut loading: ResMut<LoadingAssets>,
) {
    commands.spawn((
        Camera3d::default(),
        // Tonemapping would shift the palette colors; the lighting below is
        // balanced so lit surfaces show them as given instead.
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_TARGET, Vec3::Y),
    ));
    // Key light from above and behind the camera, so the models are readable
    // from the fixed viewpoint.
    commands.spawn((
        DirectionalLight {
            illuminance: SUN_ILLUMINANCE,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 8.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // The sun model's face points along +X; turn it towards the camera.
    let sun = asset_server.load(GltfAssetLabel::Scene(0).from_asset("sun.glb"));
    loading.track(sun.clone());
    let sun_facing = Transform::from_translation(SUN_POSITION)
        .looking_at(CAMERA_POSITION, Vec3::Y)
        .rotation
        * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    commands
        .spawn((
            Name::new("Sun"),
            Sun,
            WorldAssetRoot(sun),
            Transform::from_translation(SUN_POSITION)
                .with_rotation(sun_facing)
                .with_scale(Vec3::splat(SUN_SCALE)),
        ))
        .observe(disable_sun_shadows);
}

#[derive(Component)]
struct Sun;

fn bob_sun(time: Res<Time>, mut suns: Query<&mut Transform, With<Sun>>) {
    let phase = time.elapsed_secs() / SUN_BOB_PERIOD * std::f32::consts::TAU;
    for mut transform in &mut suns {
        transform.translation.y = SUN_POSITION.y + SUN_BOB_HEIGHT * phase.sin();
    }
}

/// The sun is far behind the scene; its shadow would only show up as a streak
/// on the water.
fn disable_sun_shadows(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
) {
    for entity in children.iter_descendants(ready.entity) {
        if meshes.contains(entity) {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
}
