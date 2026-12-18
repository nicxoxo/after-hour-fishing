//! Dusk sky: a gradient dome and sparse stars, in the owner's palette.
//!
//! The gradient is baked into vertex colors of a big inward-facing dome, so it
//! needs no custom shader (and works on WebGL2 as-is). The sun's glow around
//! its position is part of the same gradient.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    game::ReducedMotion,
    palette, scene,
    util::{hash, smoothstep},
};

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, twinkle_stars);
    }
}

/// The camera and the whole scene fit well inside this.
const RADIUS: f32 = 300.0;
const SEGMENTS: u32 = 96;
const RINGS: u32 = 48;
/// Elevation (degrees) where the gradient reaches the middle and top colors.
/// Low, so the whole violet-to-coral range shows within the camera's view.
const MIDDLE_ELEVATION: f32 = 10.0;
const TOP_ELEVATION: f32 = 32.0;
/// Strength and tightness of the warm glow around the sun.
const SUN_GLOW: f32 = 0.85;
const SUN_GLOW_FALLOFF: f32 = 6.0;

/// Stars are few and faint: this is dusk, not night.
const STAR_COUNT: u32 = 40;
const STAR_RADIUS: f32 = 250.0;
const STAR_SIZE: f32 = 0.5;
/// Lowest and highest star elevation, in degrees.
const STAR_MIN_ELEVATION: f32 = 18.0;
const STAR_MAX_ELEVATION: f32 = 80.0;

#[derive(Component)]
struct Star {
    phase: f32,
    speed: f32,
    size: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new("Sky dome"),
        Mesh3d(meshes.add(sky_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            cull_mode: None,
            // The dome is the horizon itself: fog must not flatten its gradient.
            fog_enabled: false,
            ..default()
        })),
        NotShadowCaster,
    ));

    let star_mesh = meshes.add(Sphere::new(STAR_SIZE));
    let star_material = materials.add(StandardMaterial {
        base_color: palette::CREAM,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    for index in 0..STAR_COUNT {
        let azimuth = hash(index, 1) * std::f32::consts::TAU;
        let elevation =
            STAR_MIN_ELEVATION + hash(index, 2) * (STAR_MAX_ELEVATION - STAR_MIN_ELEVATION);
        let direction = direction_from(elevation.to_radians(), azimuth);
        let size = 0.5 + hash(index, 3);
        commands.spawn((
            Name::new("Star"),
            Star {
                phase: hash(index, 4) * std::f32::consts::TAU,
                speed: 0.15 + hash(index, 5) * 0.2,
                size,
            },
            Mesh3d(star_mesh.clone()),
            MeshMaterial3d(star_material.clone()),
            Transform::from_translation(direction * STAR_RADIUS).with_scale(Vec3::splat(size)),
            NotShadowCaster,
        ));
    }
}

/// Unit direction at an elevation (radians) and azimuth.
fn direction_from(elevation: f32, azimuth: f32) -> Vec3 {
    Vec3::new(
        elevation.cos() * azimuth.sin(),
        elevation.sin(),
        elevation.cos() * azimuth.cos(),
    )
}

fn twinkle_stars(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut stars: Query<(&Star, &mut Transform)>,
) {
    if motion.0 {
        return;
    }
    let now = time.elapsed_secs();
    for (star, mut transform) in &mut stars {
        let twinkle = 0.75 + 0.25 * (now * star.speed + star.phase).sin();
        transform.scale = Vec3::splat(star.size * twinkle);
    }
}

/// Inward-facing UV dome with the gradient in its vertex colors.
fn sky_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut normals = Vec::new();

    // From a little below the horizon (hidden by the sea) to straight up.
    const MIN_ELEVATION: f32 = -5.0;
    for ring in 0..=RINGS {
        let t = ring as f32 / RINGS as f32;
        let elevation = (MIN_ELEVATION + (90.0 - MIN_ELEVATION) * t).to_radians();
        for segment in 0..=SEGMENTS {
            let azimuth = segment as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            let direction = direction_from(elevation, azimuth);
            positions.push((direction * RADIUS).to_array());
            colors.push(sky_color(direction));
            // Facing inwards; the material is double-sided anyway.
            normals.push((-direction).to_array());
        }
    }

    let row = SEGMENTS + 1;
    let mut indices = Vec::new();
    for ring in 0..RINGS {
        for segment in 0..SEGMENTS {
            let a = ring * row + segment;
            let (b, c, d) = (a + 1, a + row, a + row + 1);
            indices.extend([a, c, b, b, c, d]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

/// The sky color in a direction: the three-stop gradient plus the sun's glow.
fn sky_color(direction: Vec3) -> [f32; 4] {
    let elevation = direction.y.clamp(-1.0, 1.0).asin().to_degrees();
    let mut color = if elevation <= MIDDLE_ELEVATION {
        palette::mix(
            palette::SKY_HORIZON,
            palette::SKY_MIDDLE,
            smoothstep(0.0, MIDDLE_ELEVATION, elevation),
        )
    } else {
        palette::mix(
            palette::SKY_MIDDLE,
            palette::SKY_TOP,
            smoothstep(MIDDLE_ELEVATION, TOP_ELEVATION, elevation),
        )
    };

    let glow = direction
        .dot(scene::sun_direction())
        .max(0.0)
        .powf(SUN_GLOW_FALLOFF)
        * SUN_GLOW;
    let rim = palette::linear(palette::SUN_RIM);
    for (channel, rim) in color.iter_mut().zip(rim) {
        *channel += (rim - *channel) * glow;
    }
    color
}
