//! The fisherman: loads the model, builds its animation graph and plays the idle loop.

use std::time::Duration;

use bevy::{gltf::Gltf, prelude::*, world_serialization::WorldInstanceReady};

use crate::loading::LoadingAssets;

const MODEL: &str = "fisherman.glb";

/// Animation names as exported from Blender.
const IDLE: &str = "Idle";
const CATCH: &str = "Catch";

pub struct FishermanPlugin;

impl Plugin for FishermanPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(
            Update,
            spawn.run_if(not(resource_exists::<FishermanAnimations>)),
        );
    }
}

#[derive(Component)]
pub struct Fisherman;

/// Animation graph of the fisherman and the node of each clip in it.
#[derive(Resource)]
pub struct FishermanAnimations {
    graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    #[expect(dead_code, reason = "played by the catch interaction in Phase 3")]
    pub catch: AnimationNodeIndex,
}

#[derive(Resource)]
struct FishermanGltf(Handle<Gltf>);

fn load(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut loading: ResMut<LoadingAssets>,
) {
    let gltf = asset_server.load(MODEL);
    loading.track(gltf.clone());
    commands.insert_resource(FishermanGltf(gltf));
}

/// Waits for the glTF file to load, then spawns the fisherman.
/// Animations are looked up by name so re-exports that add clips don't break them.
fn spawn(
    mut commands: Commands,
    gltf_handle: Res<FishermanGltf>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Some(gltf) = gltfs.get(&gltf_handle.0) else {
        return;
    };

    let clip = |name: &str| {
        gltf.named_animations.get(name).cloned().unwrap_or_else(|| {
            error!("{MODEL} has no animation named {name:?}");
            Handle::default()
        })
    };
    let (graph, nodes) = AnimationGraph::from_clips([clip(IDLE), clip(CATCH)]);
    commands.insert_resource(FishermanAnimations {
        graph: graphs.add(graph),
        idle: nodes[0],
        catch: nodes[1],
    });

    let scene = gltf
        .default_scene
        .clone()
        .unwrap_or_else(|| gltf.scenes[0].clone());
    commands
        .spawn((
            Name::new("Fisherman"),
            Fisherman,
            WorldAssetRoot(scene),
            Transform::default(),
        ))
        .observe(start_idle);
}

/// Once the model's entities exist, attach the animation graph to its
/// `AnimationPlayer` and loop the idle animation.
fn start_idle(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    animations: Res<FishermanAnimations>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for entity in children.iter_descendants(ready.entity) {
        let Ok(mut player) = players.get_mut(entity) else {
            continue;
        };
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, animations.idle, Duration::ZERO)
            .repeat();
        commands
            .entity(entity)
            .insert((AnimationGraphHandle(animations.graph.clone()), transitions));
    }
}
