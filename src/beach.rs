//! The beach: a faceted low-poly sand terrain and the sea around it.
//!
//! The terrain slopes down across a diagonal shore line and rises into a point
//! where the fisherman stands (at the origin). The water is a flat plane, so the
//! waterline is wherever the terrain dips below it.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::palette;

/// Height of the sea surface. The fisherman's ground is at y = 0.
pub const WATER_LEVEL: f32 = -0.25;

/// Area covered by the sand terrain, in metres. It reaches past what the camera
/// sees of the land; beyond it there is only water.
const TERRAIN_MIN: Vec2 = Vec2::new(-110.0, -30.0);
const TERRAIN_MAX: Vec2 = Vec2::new(60.0, 100.0);
const CELL_SIZE: f32 = 1.5;
/// Random horizontal offset of each vertex, as a fraction of a cell, so the
/// triangles don't line up into a grid.
const JITTER: f32 = 0.35;
/// Random vertical offset of each vertex, in metres, so neighbouring facets
/// catch the light differently.
const HEIGHT_JITTER: f32 = 0.15;

/// Angle of the shore line from the X axis (0 would run parallel to the horizon).
/// The sea lies towards +X and +Z, the land towards −X and −Z.
const SHORE_ANGLE: f32 = 55.0_f32.to_radians();
/// Distance from the fisherman to the shore line, measured inland. The point
/// below pushes the land out past it to where he stands.
const SHORE_OFFSET: f32 = 5.0;
/// Rise of the ground per metre inland (and fall per metre out to sea).
const SHORE_SLOPE: f32 = 0.08;
/// Limits of the base slope: low dunes inland, a seabed out at sea.
const LAND_MAX: f32 = 2.2;
const SEABED_MIN: f32 = -2.0;
/// Low dunes behind the fisherman: height, scale and how far inland they start.
const DUNE_HEIGHT: f32 = 0.9;
const DUNE_SCALE: f32 = 0.055;
const DUNE_START: f32 = 2.0;
const DUNE_BLEND: f32 = 8.0;
/// Sand color bands: the wet mauve reaches this far above the waterline, and
/// the dry pink is full this far above it.
const WET_BAND: f32 = 0.12;
const DRY_BAND: f32 = 0.9;
/// How strongly shadowed dips darken towards the shadow violet.
const DIP_SHADE: f32 = 0.35;

/// The point jutting into the water around the fisherman. Its height about
/// cancels the shore slope at the origin (`SHORE_OFFSET * SHORE_SLOPE`), so the
/// crest of the point is level with where he stands.
const POINT_HEIGHT: f32 = 0.45;
const POINT_RADIUS: f32 = 4.5;

/// Small dunes and an uneven waterline.
const NOISE_AMPLITUDE: f32 = 0.2;
const NOISE_SCALE: f32 = 0.18;

/// The ground is flat at y = 0 within this distance of the fisherman, then
/// blends into the terrain over `FLAT_BLEND`.
const FLAT_RADIUS: f32 = 1.5;
const FLAT_BLEND: f32 = 1.5;

pub struct BeachPlugin;
impl Plugin for BeachPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Without reflections the owner's colors don't wash out under specular
    // highlights.
    commands.spawn((
        Name::new("Sand"),
        Mesh3d(meshes.add(terrain_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            // Vertex colors carry the sand's wet/dry bands.
            base_color: Color::WHITE,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..default()
        })),
    ));
}

/// A jittered grid following [`height`], with flat-shaded triangles.
fn terrain_mesh() -> Mesh {
    let cells = ((TERRAIN_MAX - TERRAIN_MIN) / CELL_SIZE).ceil().as_uvec2();
    let (columns, rows) = (cells.x + 1, cells.y + 1);

    let mut positions = Vec::with_capacity((columns * rows) as usize);
    let mut colors = Vec::with_capacity((columns * rows) as usize);
    for row in 0..rows {
        for column in 0..columns {
            let mut point = TERRAIN_MIN + Vec2::new(column as f32, row as f32) * CELL_SIZE;
            // Keep the outer edge straight so the terrain has no gaps at its border.
            let mut bump = 0.0;
            if column > 0 && column < columns - 1 && row > 0 && row < rows - 1 {
                let jitter = Vec2::new(hash(column, row, 1), hash(column, row, 2)) - 0.5;
                point += jitter * 2.0 * JITTER * CELL_SIZE;
                bump = (hash(column, row, 3) - 0.5) * 2.0 * HEIGHT_JITTER;
            }
            let y = height(point, bump);
            positions.push([point.x, y, point.y]);
            colors.push(sand_color(point, y));
        }
    }

    let mut indices = Vec::with_capacity((cells.x * cells.y * 6) as usize);
    for row in 0..cells.y {
        for column in 0..cells.x {
            let corner = row * columns + column;
            let (a, b, c, d) = (corner, corner + 1, corner + columns, corner + columns + 1);
            // Alternate the diagonal so the facets don't all lean the same way.
            if (row + column) % 2 == 0 {
                indices.extend([a, c, b, b, c, d]);
            } else {
                indices.extend([a, c, d, a, d, b]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// Sand color at a point: wet mauve at the waterline, dry dusty pink above,
/// darker violet in the shade of dips.
fn sand_color(point: Vec2, height: f32) -> [f32; 4] {
    let above = height - WATER_LEVEL;
    let dry = smoothstep(WET_BAND, DRY_BAND, above);
    let mut color = palette::mix(palette::SAND_WET, palette::SAND_DRY, dry);
    let shade = DIP_SHADE * (1.0 - dry) * (0.4 + 0.6 * value_noise(point * 0.6));
    let shadow = palette::linear(palette::SAND_SHADOW);
    for (channel, shadow) in color.iter_mut().zip(shadow) {
        *channel += (shadow - *channel) * shade;
    }
    color
}

/// Direction out to sea on the XZ plane.
pub fn seaward() -> Vec2 {
    Vec2::new(SHORE_ANGLE.sin(), SHORE_ANGLE.cos())
}

/// Ground height at a point on the XZ plane, as the terrain mesh sees it
/// (without the per-vertex jitter). Used to color the sea by depth.
pub fn ground_height(point: Vec2) -> f32 {
    height(point, 0.0)
}

/// Ground height at a point on the XZ plane, plus a per-vertex `bump`.
fn height(point: Vec2, bump: f32) -> f32 {
    // Distance out to sea, across the diagonal shore line.
    let seaward = Vec2::new(SHORE_ANGLE.sin(), SHORE_ANGLE.cos());
    let offshore = point.dot(seaward) + SHORE_OFFSET;
    let slope = (-offshore * SHORE_SLOPE).clamp(SEABED_MIN, LAND_MAX);

    let point_bump = POINT_HEIGHT * (-(point.length() / POINT_RADIUS).powi(2)).exp();
    let unevenness = NOISE_AMPLITUDE * (value_noise(point * NOISE_SCALE) - 0.5) * 2.0;
    // Low dunes inland, fading in behind the fisherman.
    let inland = smoothstep(DUNE_START, DUNE_START + DUNE_BLEND, -offshore);
    let dunes = DUNE_HEIGHT * (value_noise(point * DUNE_SCALE) - 0.5) * 2.0 * inland;

    // Flat ground where the fisherman stands.
    let flat = smoothstep(FLAT_RADIUS, FLAT_RADIUS + FLAT_BLEND, point.length());

    (slope + point_bump + unevenness + bump + dunes) * flat
}

/// Smooth noise in 0..1, interpolated between hashed values on a unit grid.
fn value_noise(point: Vec2) -> f32 {
    let cell = point.floor();
    // Wrapping keeps negative cells distinct from positive ones.
    let (x, z) = (cell.x as i32 as u32, cell.y as i32 as u32);
    let (x1, z1) = (x.wrapping_add(1), z.wrapping_add(1));
    let t = point - cell;
    let t = t * t * (3.0 - 2.0 * t);
    let top = hash(x, z, 0).lerp(hash(x1, z, 0), t.x);
    let bottom = hash(x, z1, 0).lerp(hash(x1, z1, 0), t.x);
    top.lerp(bottom, t.y)
}

/// Deterministic pseudo-random value in 0..1 for a grid point and a channel.
fn hash(x: u32, z: u32, channel: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x8DA6_B343)
        .wrapping_add(z.wrapping_mul(0xD816_3841))
        .wrapping_add(channel.wrapping_mul(0xCB1A_B31F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1 << 24) as f32
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
