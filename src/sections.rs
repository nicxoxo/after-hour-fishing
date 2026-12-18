//! The four portfolio sections and the object fished up for each one.
//!
//! The objects are placeholder meshes built from Bevy primitives. The real
//! models are `.glb` files made in Blender (see `docs/TASKS.md`, Phase 4);
//! [`spawn_object`] is the only place that has to change to use them.

use bevy::prelude::*;

/// A section of the portfolio, in fishing order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    About,
    Cv,
    Projects,
    Contact,
}

/// All sections, left to right.
pub const SECTIONS: [Section; 4] = [
    Section::About,
    Section::Cv,
    Section::Projects,
    Section::Contact,
];

impl Section {
    /// Position in [`SECTIONS`]; also the index of its glow spot.
    pub fn index(self) -> usize {
        match self {
            Section::About => 0,
            Section::Cv => 1,
            Section::Projects => 2,
            Section::Contact => 3,
        }
    }

    /// The object that stands for this section.
    pub fn object_name(self) -> &'static str {
        match self {
            Section::About => "ID card",
            Section::Cv => "Manuscript",
            Section::Projects => "Trophy",
            Section::Contact => "Message in a bottle",
        }
    }
}

/// Root of a fished-up section object.
#[derive(Component)]
pub struct SectionObject;

/// Spawns the object for `section` at `transform` and returns its root entity.
///
/// TODO(owner content): the placeholder meshes below are approximations; the
/// real `.glb` models replace each arm without touching the interaction code.
pub fn spawn_object(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    section: Section,
    transform: Transform,
) -> Entity {
    let mut material = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.8,
            ..default()
        })
    };

    let root = commands
        .spawn((Name::new(section.object_name()), SectionObject, transform))
        .id();

    // Each part: [mesh, material, local transform].
    let parts: Vec<(Mesh, Handle<StandardMaterial>, Transform)> = match section {
        Section::About => vec![
            (
                Cuboid::new(0.5, 0.32, 0.03).into(),
                material(crate::palette::CREAM),
                Transform::default(),
            ),
            (
                Cuboid::new(0.12, 0.16, 0.01).into(),
                material(crate::palette::SKY_TOP),
                Transform::from_xyz(-0.14, 0.02, 0.02),
            ),
            (
                Cuboid::new(0.22, 0.03, 0.01).into(),
                material(crate::palette::GOLD),
                Transform::from_xyz(0.08, -0.08, 0.02),
            ),
        ],
        Section::Cv => (0..3)
            .map(|page| {
                (
                    Cuboid::new(0.4, 0.5, 0.02).into(),
                    material(crate::palette::SAND_DRY),
                    Transform::from_xyz(
                        page as f32 * 0.02,
                        page as f32 * 0.01,
                        page as f32 * 0.025,
                    )
                    .with_rotation(Quat::from_rotation_z(page as f32 * 0.06)),
                )
            })
            .collect(),
        Section::Projects => vec![
            (
                Cylinder::new(0.12, 0.06).into(),
                material(crate::palette::SEA_DEEP),
                Transform::from_xyz(0.0, -0.2, 0.0),
            ),
            (
                Cylinder::new(0.03, 0.12).into(),
                material(crate::palette::GOLD),
                Transform::from_xyz(0.0, -0.08, 0.0),
            ),
            (
                Sphere::new(0.14).into(),
                material(crate::palette::SAND_DRY),
                Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(1.0, 1.3, 1.0)),
            ),
        ],
        Section::Contact => vec![
            (
                Cylinder::new(0.07, 0.3).into(),
                material(crate::palette::CREAM),
                Transform::from_xyz(0.0, -0.05, 0.0),
            ),
            (
                Cylinder::new(0.03, 0.1).into(),
                material(crate::palette::CREAM),
                Transform::from_xyz(0.0, 0.14, 0.0),
            ),
            (
                Cuboid::new(0.04, 0.04, 0.04).into(),
                material(crate::palette::SAND_DRY),
                Transform::from_xyz(0.0, 0.21, 0.0),
            ),
        ],
    };

    let children: Vec<Entity> = parts
        .into_iter()
        .map(|(mesh, material, transform)| {
            commands
                .spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material),
                    transform,
                ))
                .id()
        })
        .collect();
    commands.entity(root).add_children(&children);
    root
}
