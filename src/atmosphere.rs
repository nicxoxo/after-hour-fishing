//! Floating motes of light, like dust or sea spray catching the last light.

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{game::ReducedMotion, palette, util::hash};

pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, drift_motes);
    }
}

/// Sparse, large, very slow motes over the beach and the near water.
const MOTE_COUNT: u32 = 28;
const MOTE_MIN: Vec3 = Vec3::new(-12.0, 0.8, 0.0);
const MOTE_MAX: Vec3 = Vec3::new(14.0, 6.0, 24.0);
/// Upward speed (metres per second) and the span they rise before wrapping.
const MOTE_RISE: f32 = 0.12;
const MOTE_RISE_SPAN: f32 = 6.0;
/// Sideways wander, in metres.
const MOTE_DRIFT: f32 = 0.6;

#[derive(Component)]
struct Mote {
    origin: Vec3,
    phase: f32,
    speed: f32,
    size: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let mut material = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color.with_alpha(0.25),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })
    };
    let cream = material(palette::CREAM);
    let gold = material(palette::GOLD);

    for index in 0..MOTE_COUNT {
        let origin = MOTE_MIN
            + Vec3::new(
                hash(index, 1) * (MOTE_MAX.x - MOTE_MIN.x),
                hash(index, 2) * (MOTE_MAX.y - MOTE_MIN.y),
                hash(index, 3) * (MOTE_MAX.z - MOTE_MIN.z),
            );
        let size = 0.03 + hash(index, 4) * 0.07;
        commands.spawn((
            Name::new("Light mote"),
            Mote {
                origin,
                phase: hash(index, 5) * std::f32::consts::TAU,
                speed: 0.5 + hash(index, 6),
                size,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(if index % 2 == 0 {
                cream.clone()
            } else {
                gold.clone()
            }),
            Transform::from_translation(origin).with_scale(Vec3::splat(size)),
            NotShadowCaster,
        ));
    }
}

fn drift_motes(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut motes: Query<(&Mote, &mut Transform)>,
) {
    if motion.0 {
        return;
    }
    let now = time.elapsed_secs();
    for (mote, mut transform) in &mut motes {
        let rise = (now * MOTE_RISE * mote.speed) % MOTE_RISE_SPAN;
        transform.translation = mote.origin
            + Vec3::new(
                (now * 0.05 * mote.speed + mote.phase).sin() * MOTE_DRIFT,
                rise,
                (now * 0.04 * mote.speed + mote.phase * 1.3).cos() * MOTE_DRIFT,
            );
        let twinkle = 0.6 + 0.4 * (now * 0.4 + mote.phase).sin();
        transform.scale = Vec3::splat(mote.size * twinkle);
    }
}
