//! Static parts of the scene: camera, lights, sky and the sun. The sand and the
//! water are in `beach.rs`.

use bevy::{
    color::LinearRgba,
    gltf::GltfAssetLabel,
    light::NotShadowCaster,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::view::{DebandDither, Tonemapping},
    world_serialization::WorldInstanceReady,
};

use crate::{game::ReducedMotion, loading::LoadingAssets, palette};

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
const SUN_ILLUMINANCE: f32 = 4_200.0;
const AMBIENT_BRIGHTNESS: f32 = 700.0;

/// The sea edge melts into the sky between these distances.
const FOG_START: f32 = 35.0;
const FOG_END: f32 = 140.0;

/// Concentric discs behind the sun: radius and alpha of each.
const HALO_RADII: [f32; 3] = [7.0, 12.0, 18.0];
const HALO_ALPHAS: [f32; 3] = [0.5, 0.3, 0.15];
/// Seconds per full breath of the halo.
const HALO_BREATH_PERIOD: f32 = 7.0;

/// Seconds per full color-breathing cycle: long and subtle, so a screenshot at
/// any moment still looks composed.
const BREATH_PERIOD: f32 = 45.0;
/// How far the breathing swings each color, as a fraction towards the other.
const BREATH_AMOUNT: f32 = 0.25;

/// Camera sway, in metres and radians: millimetres, not a moving camera.
const SWAY_TRANSLATION: f32 = 0.012;
const SWAY_ROTATION: f32 = 0.0025;

pub struct ScenePlugin;

/// Transform of the fixed camera. Shared with `game.rs`, which places the
/// caught object relative to it.
pub fn camera_transform() -> Transform {
    Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_TARGET, Vec3::Y)
}

/// Direction from the camera to the sun, for the sky's glow around it.
pub fn sun_direction() -> Vec3 {
    (SUN_POSITION - CAMERA_POSITION).normalize()
}

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(palette::SKY_HORIZON))
            .insert_resource(GlobalAmbientLight {
                color: palette::AMBIENT_VIOLET,
                brightness: AMBIENT_BRIGHTNESS,
                ..default()
            })
            .add_systems(Startup, setup)
            .add_systems(Update, (bob_sun, breathe_halo, breathe_light, sway_camera));
    }
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut loading: ResMut<LoadingAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        // Tonemapping would shift the palette colors; the lighting below is
        // balanced so lit surfaces show them as given instead.
        Tonemapping::None,
        DebandDither::Disabled,
        // The sea edge fades into the horizon instead of ending on a hard line.
        DistanceFog {
            color: palette::SKY_HORIZON,
            directional_light_color: palette::SUN_RIM,
            directional_light_exponent: 30.0,
            falloff: FogFalloff::Linear {
                start: FOG_START,
                end: FOG_END,
            },
        },
        camera_transform(),
    ));
    // Warm, low key light from the setting sun, with violet ambient so the
    // shadows never go grey or black.
    commands.spawn((
        DirectionalLight {
            color: palette::SUNSET_LIGHT,
            illuminance: SUN_ILLUMINANCE,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(26.0, 18.0, 18.0).looking_at(Vec3::new(0.0, 0.0, 4.0), Vec3::Y),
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

    // A soft coral halo behind the sun, breathing slowly.
    let behind_sun = sun_direction() * 2.0;
    for (index, (radius, alpha)) in HALO_RADII.iter().zip(HALO_ALPHAS).enumerate() {
        // The inner ring is the sun's own cream, the outer ones its coral rim.
        let color = if index == 0 {
            palette::SUN
        } else {
            palette::SUN_RIM
        };
        commands.spawn((
            Name::new("Sun halo"),
            SunHalo(index),
            Mesh3d(meshes.add(Circle::new(*radius))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color.with_alpha(alpha),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                cull_mode: None,
                fog_enabled: false,
                ..default()
            })),
            Transform::from_translation(SUN_POSITION + behind_sun),
            NotShadowCaster,
        ));
    }
}

#[derive(Component)]
struct Sun;

/// One of the halo's rings; the index staggers their breathing.
#[derive(Component)]
struct SunHalo(usize);

fn bob_sun(time: Res<Time>, mut suns: Query<&mut Transform, With<Sun>>) {
    let phase = time.elapsed_secs() / SUN_BOB_PERIOD * std::f32::consts::TAU;
    for mut transform in &mut suns {
        transform.translation.y = SUN_POSITION.y + SUN_BOB_HEIGHT * phase.sin();
    }
}

fn breathe_halo(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut halos: Query<(&SunHalo, &mut Transform)>,
) {
    for (halo, mut transform) in &mut halos {
        let scale = if motion.0 {
            1.0
        } else {
            let phase = time.elapsed_secs() / HALO_BREATH_PERIOD * std::f32::consts::TAU
                + halo.0 as f32 * 0.6;
            1.0 + 0.05 * phase.sin()
        };
        transform.scale = Vec3::splat(scale);
    }
}

/// A blend between two palette colors, for the slow breathing.
fn blend(from: Color, to: Color, t: f32) -> Color {
    let mixed = palette::mix(from, to, t);
    Color::LinearRgba(LinearRgba::new(mixed[0], mixed[1], mixed[2], mixed[3]))
}

/// The whole scene shifts color almost imperceptibly over a long cycle: the
/// psychedelic pulse. The coral horizon deepens towards magenta and back.
fn breathe_light(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut lights: Query<&mut DirectionalLight>,
    mut fogs: Query<&mut DistanceFog>,
    mut clear: ResMut<ClearColor>,
) {
    let t = if motion.0 {
        0.0
    } else {
        0.5 + 0.5 * (time.elapsed_secs() / BREATH_PERIOD * std::f32::consts::TAU).sin()
    };
    let amount = BREATH_AMOUNT * t;
    for mut light in &mut lights {
        light.color = blend(palette::SUNSET_LIGHT, palette::SKY_HORIZON, amount);
    }
    for mut fog in &mut fogs {
        fog.color = blend(palette::SKY_HORIZON, palette::SKY_MIDDLE, amount);
    }
    clear.0 = blend(palette::SKY_HORIZON, palette::SKY_MIDDLE, amount * 0.6);
}

/// An extremely slow, tiny drift of the fixed camera. Text and selection stay
/// readable: it is millimetres and a fraction of a degree.
fn sway_camera(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let base = camera_transform();
    let t = time.elapsed_secs();
    let (translation, rotation) = if motion.0 {
        (Vec3::ZERO, Quat::IDENTITY)
    } else {
        (
            Vec3::new(
                SWAY_TRANSLATION * (t * 0.21).sin(),
                SWAY_TRANSLATION * 0.7 * (t * 0.17).cos(),
                0.0,
            ),
            Quat::from_rotation_y(SWAY_ROTATION * (t * 0.13).sin())
                * Quat::from_rotation_x(SWAY_ROTATION * 0.6 * (t * 0.11).cos()),
        )
    };
    for mut transform in &mut cameras {
        transform.translation = base.translation + translation;
        transform.rotation = base.rotation * rotation;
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
