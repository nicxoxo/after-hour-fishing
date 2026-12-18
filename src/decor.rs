//! Sparse low-poly beach details and the distant headland.
//!
//! Everything here is code and primitives, kept sparse so the fisherman and
//! the four spots stay the subject.

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{beach, game::ReducedMotion, palette, util::hash};

pub struct DecorPlugin;

impl Plugin for DecorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, sway_grass);
    }
}

const ROCK_COUNT: u32 = 7;
const SHELL_COUNT: u32 = 6;
const GRASS_COUNT: u32 = 12;

/// Scatter area on the sand. The shore runs diagonally: −X / −Z is land.
const SCATTER_MIN: Vec2 = Vec2::new(-18.0, -8.0);
const SCATTER_MAX: Vec2 = Vec2::new(-1.0, 12.0);

/// The headland sits inside the fog, so it reads as a faint silhouette.
const HEADLAND_Z: f32 = 100.0;
const HEADLAND_HALF_WIDTH: f32 = 140.0;
const HEADLAND_COLUMNS: u32 = 40;

#[derive(Component)]
struct Grass {
    phase: f32,
    speed: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Rocks: squashed low-poly spheres in the shadow violet.
    let rock_mesh = meshes.add(low_poly_sphere());
    let rock_material = materials.add(StandardMaterial {
        base_color: palette::SAND_SHADOW,
        perceptual_roughness: 0.9,
        ..default()
    });
    for index in 0..ROCK_COUNT {
        let point = scatter(index);
        let ground = beach::ground_height(point);
        commands.spawn((
            Name::new("Rock"),
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_material.clone()),
            Transform::from_xyz(point.x, ground, point.y)
                .with_scale(Vec3::new(
                    0.25 + hash(index, 20) * 0.45,
                    0.15 + hash(index, 21) * 0.25,
                    0.25 + hash(index, 22) * 0.45,
                ))
                .with_rotation(Quat::from_rotation_y(
                    hash(index, 23) * std::f32::consts::TAU,
                )),
        ));
    }

    // Shells: small flattened cream spheres.
    let shell_material = materials.add(StandardMaterial {
        base_color: palette::CREAM,
        perceptual_roughness: 0.7,
        ..default()
    });
    for index in 0..SHELL_COUNT {
        let point = scatter(index + 100);
        let ground = beach::ground_height(point);
        commands.spawn((
            Name::new("Shell"),
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(shell_material.clone()),
            Transform::from_xyz(point.x, ground + 0.02, point.y)
                .with_scale(Vec3::new(0.12, 0.04, 0.1))
                .with_rotation(Quat::from_rotation_y(
                    hash(index, 24) * std::f32::consts::TAU,
                )),
        ));
    }

    // One piece of driftwood.
    let driftwood_point = scatter(200);
    commands.spawn((
        Name::new("Driftwood"),
        Mesh3d(meshes.add(Cuboid::new(1.4, 0.1, 0.18))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: palette::SAND_WET,
            perceptual_roughness: 1.0,
            ..default()
        })),
        Transform::from_xyz(
            driftwood_point.x,
            beach::ground_height(driftwood_point) + 0.05,
            driftwood_point.y,
        )
        .with_rotation(Quat::from_rotation_y(0.7)),
    ));

    // Grass tufts: thin blades that sway.
    let grass_mesh = meshes.add(Cuboid::new(0.03, 0.5, 0.03));
    let grass_material = materials.add(StandardMaterial {
        base_color: palette::SKY_MIDDLE,
        perceptual_roughness: 1.0,
        ..default()
    });
    for index in 0..GRASS_COUNT {
        let point = scatter(index + 300);
        let ground = beach::ground_height(point);
        commands.spawn((
            Name::new("Beach grass"),
            Grass {
                phase: hash(index, 30) * std::f32::consts::TAU,
                speed: 0.7 + hash(index, 31) * 0.6,
            },
            Mesh3d(grass_mesh.clone()),
            MeshMaterial3d(grass_material.clone()),
            Transform::from_xyz(point.x, ground + 0.25, point.y).with_scale(Vec3::new(
                1.0,
                0.6 + hash(index, 32) * 0.8,
                1.0,
            )),
        ));
    }

    // The headland: a low silhouette on the horizon, melted by the fog.
    commands.spawn((
        Name::new("Headland"),
        Mesh3d(meshes.add(headland_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: palette::SEA_DEEP,
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, HEADLAND_Z),
        NotShadowCaster,
    ));
}

fn sway_grass(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut grasses: Query<(&Grass, &mut Transform)>,
) {
    if motion.0 {
        return;
    }
    let now = time.elapsed_secs();
    for (grass, mut transform) in &mut grasses {
        transform.rotation = Quat::from_rotation_z(0.08 * (now * grass.speed + grass.phase).sin());
    }
}

/// A jagged ridge strip, drawn once at the horizon.
fn headland_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for column in 0..=HEADLAND_COLUMNS {
        let t = column as f32 / HEADLAND_COLUMNS as f32;
        let x = -HEADLAND_HALF_WIDTH + t * HEADLAND_HALF_WIDTH * 2.0;
        let ridge = 2.0 + 4.0 * hash(column, 40) + 4.0 * (t * std::f32::consts::PI).sin();
        for y in [-1.0, ridge] {
            positions.push([x, y, 0.0]);
            // Facing the camera (which looks from −Z).
            normals.push([0.0, 0.0, -1.0]);
        }
        if column > 0 {
            let base = (column - 1) * 2;
            indices.extend([base, base + 1, base + 2, base + 2, base + 1, base + 3]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

/// A cheap sphere for the small decorative shapes: an icosphere, not the
/// high-resolution default UV sphere (tens of thousands of triangles).
fn low_poly_sphere() -> Mesh {
    Sphere::new(1.0).mesh().ico(2).unwrap()
}

/// A random point on the sand above the waterline, deterministic per index.
fn scatter(index: u32) -> Vec2 {
    for attempt in 0..8 {
        let x = SCATTER_MIN.x + hash(index, attempt * 2) * (SCATTER_MAX.x - SCATTER_MIN.x);
        let z = SCATTER_MIN.y + hash(index, attempt * 2 + 1) * (SCATTER_MAX.y - SCATTER_MIN.y);
        let point = Vec2::new(x, z);
        if beach::ground_height(point) > beach::WATER_LEVEL + 0.2 {
            return point;
        }
    }
    Vec2::new(-12.0, 0.0)
}
