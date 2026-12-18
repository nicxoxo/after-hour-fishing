//! The sea: a depth-colored water surface, the sun's glitter path and sparse
//! gold sparkles on the water.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{
    beach,
    game::ReducedMotion,
    palette,
    util::{hash, smoothstep},
};

pub struct SeaPlugin;

impl Plugin for SeaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (flicker_glints, wash_foam));
    }
}

/// The water covers the whole beach area and reaches past the fog, so its edge
/// never shows.
const WATER_MIN: Vec2 = Vec2::new(-110.0, -30.0);
const WATER_MAX: Vec2 = Vec2::new(160.0, 400.0);
const WATER_CELLS: u32 = 120;
/// Depth over which the water goes from shore teal to deep ink.
const SHALLOW_DEPTH: f32 = 1.8;

/// The pink-gold path of light under the sun, from the shore out to sea.
const GLINT_COUNT: u32 = 80;
const GLINT_START: Vec3 = Vec3::new(3.0, beach::WATER_LEVEL, 5.0);
const GLINT_END: Vec3 = Vec3::new(17.0, beach::WATER_LEVEL, 44.0);
/// Sideways scatter of the glints around the path's center line.
const GLINT_SPREAD: f32 = 2.2;

/// Sparse gold sparkles on the crests, around the near water.
const SPARKLE_COUNT: u32 = 24;
const SPARKLE_MIN: Vec2 = Vec2::new(-6.0, 2.0);
const SPARKLE_MAX: Vec2 = Vec2::new(10.0, 22.0);

/// Foam: patches along the waterline, washing in and out.
const FOAM_SEGMENTS: u32 = 64;
const FOAM_LENGTH: f32 = 100.0;
/// How far the foam edge advances and retreats, in metres.
const FOAM_WASH: f32 = 0.4;
/// How far inland / seaward to look for the waterline, and the step.
const FOAM_SEARCH_INLAND: f32 = 30.0;
const FOAM_SEARCH_SEAWARD: f32 = 50.0;
const FOAM_STEP: f32 = 0.25;

/// One shimmering patch of light on the water. Its X/Z scale flickers.
#[derive(Component)]
struct Glint {
    phase: f32,
    speed: f32,
    size: Vec2,
}

/// One foam patch at the waterline.
#[derive(Component)]
struct Foam {
    origin: Vec3,
    phase: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Unlit, so the owner's colors show exactly; vertex colors carry the
    // shallow-to-deep gradient.
    commands.spawn((
        Name::new("Water"),
        Mesh3d(meshes.add(water_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            ..default()
        })),
    ));

    let glint_mesh = meshes.add(Cuboid::new(1.0, 0.01, 1.0));
    let warm = materials.add(StandardMaterial {
        base_color: palette::GOLD,
        unlit: true,
        ..default()
    });
    let coral = materials.add(StandardMaterial {
        base_color: palette::SKY_HORIZON,
        unlit: true,
        ..default()
    });

    // The glitter path: patches along the line from the shore to the sun,
    // scattered sideways and stretched along the line.
    let direction = (GLINT_END - GLINT_START).normalize();
    let side = Vec3::new(direction.z, 0.0, -direction.x);
    for index in 0..GLINT_COUNT {
        let t = (index as f32 + 0.5) / GLINT_COUNT as f32;
        let spread = (hash(index, 1) - 0.5) * GLINT_SPREAD * (1.0 - 0.5 * t);
        let length = 0.5 + hash(index, 2) * 1.6;
        let width = 0.05 + hash(index, 3) * 0.12;
        commands.spawn((
            Name::new("Sun glitter"),
            Glint {
                phase: hash(index, 4) * std::f32::consts::TAU,
                speed: 1.5 + hash(index, 5) * 2.5,
                size: Vec2::new(length, width),
            },
            Mesh3d(glint_mesh.clone()),
            MeshMaterial3d(if index % 3 == 0 {
                coral.clone()
            } else {
                warm.clone()
            }),
            Transform::from_translation(GLINT_START.lerp(GLINT_END, t) + side * spread)
                .with_rotation(Quat::from_rotation_y((-direction.z).atan2(direction.x)))
                .with_scale(Vec3::new(length, 1.0, width)),
            NotShadowCaster,
        ));
    }

    // Sparse sparkles elsewhere on the near water.
    for index in 0..SPARKLE_COUNT {
        let point = SPARKLE_MIN
            + Vec2::new(
                hash(index, 6) * (SPARKLE_MAX.x - SPARKLE_MIN.x),
                hash(index, 7) * (SPARKLE_MAX.y - SPARKLE_MIN.y),
            );
        let size = Vec2::new(0.12 + hash(index, 8) * 0.25, 0.03 + hash(index, 9) * 0.05);
        commands.spawn((
            Name::new("Sparkle"),
            Glint {
                phase: hash(index, 10) * std::f32::consts::TAU,
                speed: 2.0 + hash(index, 11) * 3.0,
                size,
            },
            Mesh3d(glint_mesh.clone()),
            MeshMaterial3d(warm.clone()),
            Transform::from_xyz(point.x, beach::WATER_LEVEL + 0.005, point.y)
                .with_scale(Vec3::new(size.x, 1.0, size.y)),
            NotShadowCaster,
        ));
    }

    // Foam: a soft line of patches where the water meets the sand. The
    // waterline is found by marching out to sea from inland until the ground
    // drops below the water surface.
    let seaward = beach::seaward();
    let tangent = Vec2::new(seaward.y, -seaward.x);
    let foam_mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let foam_material = materials.add(StandardMaterial {
        base_color: palette::FOAM.with_alpha(0.5),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for index in 0..FOAM_SEGMENTS {
        let t = index as f32 / FOAM_SEGMENTS as f32;
        let along = tangent * ((t - 0.5) * FOAM_LENGTH);
        let mut distance = -FOAM_SEARCH_INLAND;
        while distance < FOAM_SEARCH_SEAWARD
            && beach::ground_height(along + seaward * distance) > beach::WATER_LEVEL
        {
            distance += FOAM_STEP;
        }
        if distance >= FOAM_SEARCH_SEAWARD {
            continue;
        }
        let point = along + seaward * distance;
        commands.spawn((
            Name::new("Foam"),
            Foam {
                origin: Vec3::new(point.x, beach::WATER_LEVEL + 0.03, point.y),
                phase: t * 9.0,
            },
            Mesh3d(foam_mesh.clone()),
            MeshMaterial3d(foam_material.clone()),
            Transform::from_xyz(point.x, beach::WATER_LEVEL + 0.03, point.y).with_scale(Vec3::new(
                0.32 + hash(index, 12) * 0.25,
                0.03,
                0.14 + hash(index, 13) * 0.1,
            )),
            NotShadowCaster,
        ));
    }
}

fn wash_foam(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut foams: Query<(&Foam, &mut Transform)>,
) {
    let now = time.elapsed_secs();
    let seaward = beach::seaward();
    for (foam, mut transform) in &mut foams {
        let wash = if motion.0 {
            0.0
        } else {
            FOAM_WASH * (now * 0.4 + foam.phase).sin()
        };
        transform.translation = foam.origin + Vec3::new(seaward.x, 0.0, seaward.y) * wash;
    }
}

fn flicker_glints(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut glints: Query<(&Glint, &mut Transform)>,
) {
    let now = time.elapsed_secs();
    for (glint, mut transform) in &mut glints {
        let flicker = if motion.0 {
            0.6
        } else {
            0.25 + 0.75 * (0.5 + 0.5 * (now * glint.speed + glint.phase).sin()).powi(2)
        };
        transform.scale = Vec3::new(glint.size.x * flicker, 1.0, glint.size.y);
    }
}

/// Water grid with vertex colors: teal violet where it is shallow (near the
/// shore), deep ink out to sea.
fn water_mesh() -> Mesh {
    let cell = (WATER_MAX - WATER_MIN) / WATER_CELLS as f32;
    let row = WATER_CELLS + 1;

    let mut positions = Vec::with_capacity((row * row) as usize);
    let mut colors = Vec::with_capacity((row * row) as usize);
    let mut normals = Vec::with_capacity((row * row) as usize);
    for z in 0..=WATER_CELLS {
        for x in 0..=WATER_CELLS {
            let point = WATER_MIN + Vec2::new(x as f32, z as f32) * cell;
            let depth = (beach::WATER_LEVEL - beach::ground_height(point)).max(0.0);
            positions.push([point.x, beach::WATER_LEVEL, point.y]);
            colors.push(palette::mix(
                palette::SEA_SHALLOW,
                palette::SEA_DEEP,
                smoothstep(0.0, SHALLOW_DEPTH, depth),
            ));
            normals.push(Vec3::Y.to_array());
        }
    }

    let mut indices = Vec::new();
    for z in 0..WATER_CELLS {
        for x in 0..WATER_CELLS {
            let a = z * row + x;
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
