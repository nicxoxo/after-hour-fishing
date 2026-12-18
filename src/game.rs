//! Game flow after the preloader: the fishing view, its selection, the catch
//! and the section panel. The welcome overlay lives in `welcome.rs`.

use std::time::Duration;

use bevy::{picking::prelude::*, prelude::*};

use crate::{
    content::{self, Language},
    fisherman::FishermanAnimations,
    palette, scene,
    sections::{self, SECTIONS, Section, SectionObject},
};

/// Where the four glow spots sit on the water, left to right on screen, one
/// per section in [`SECTIONS`] order. Heights are just above the water surface.
const SPOT_POSITIONS: [Vec3; 4] = [
    Vec3::new(-1.0, -0.23, 4.2),
    Vec3::new(0.3, -0.23, 5.0),
    Vec3::new(1.6, -0.23, 4.6),
    Vec3::new(2.9, -0.23, 3.8),
];
const SPOT_RADIUS: f32 = 0.45;
/// Height of the selection arrow above the water.
const ARROW_HEIGHT: f32 = 1.1;
const ARROW_BOB_HEIGHT: f32 = 0.12;
const ARROW_BOB_PERIOD: f32 = 1.6;

/// The caught object ends up this far in front of the camera, this far left of
/// center and slightly below it (in camera space, in metres).
const OBJECT_DISTANCE: f32 = 2.6;
const OBJECT_LEFT: f32 = 0.75;
const OBJECT_DOWN: f32 = 0.15;
const OBJECT_SCALE: f32 = 0.6;

/// Time for the object to rise out of the water into view.
const RISE_SECONDS: f32 = 1.0;
/// Same, when the system asks for reduced motion.
const RISE_SECONDS_REDUCED: f32 = 0.25;

const PANEL_HINT: &str = "Esc or Enter: back to the water";
const FISHING_HINT: &str = "A / D: choose   Enter: fish";

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameState>()
            .init_resource::<Language>()
            .init_resource::<Selection>()
            .init_resource::<PendingCatch>()
            .init_resource::<CatchState>()
            .init_resource::<ReducedMotion>()
            .add_systems(Startup, (setup_fishing, setup_hud, detect_reduced_motion))
            .add_systems(
                Update,
                (
                    select_spot.run_if(state_is(GameState::Fishing)),
                    move_arrow,
                    queue_catch.run_if(state_is(GameState::Fishing)),
                    begin_catch,
                    animate_catch,
                    close_section,
                    cycle_language,
                    update_hud,
                    pulse_spots,
                    sync_panel,
                ),
            );
    }
}

/// What the player is looking at.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    /// Welcome overlay over the scene.
    #[default]
    Welcome,
    /// Choosing between the glow spots.
    Fishing,
    /// A caught object and its section panel are shown.
    Viewing,
}

fn state_is(state: GameState) -> impl Fn(Res<GameState>) -> bool {
    move |current: Res<GameState>| *current == state
}

/// Index in [`SECTIONS`] of the selected glow spot.
#[derive(Resource, Default)]
pub struct Selection(pub usize);

impl Selection {
    fn next(&mut self) {
        self.0 = (self.0 + 1) % SECTIONS.len();
    }

    fn previous(&mut self) {
        self.0 = (self.0 + SECTIONS.len() - 1) % SECTIONS.len();
    }
}

/// A section asked for by another module (the welcome screen's direct links),
/// fished up on the next frame.
#[derive(Resource, Default)]
pub struct PendingCatch(pub Option<Section>);

#[derive(Resource, Default)]
enum CatchState {
    #[default]
    Idle,
    Rising {
        entity: Entity,
        from: Vec3,
        elapsed: f32,
        section: Section,
    },
    Shown {
        entity: Entity,
        section: Section,
    },
}

impl Clone for CatchState {
    fn clone(&self) -> Self {
        match self {
            CatchState::Idle => CatchState::Idle,
            CatchState::Rising {
                entity,
                from,
                elapsed,
                section,
            } => CatchState::Rising {
                entity: *entity,
                from: *from,
                elapsed: *elapsed,
                section: *section,
            },
            CatchState::Shown { entity, section } => CatchState::Shown {
                entity: *entity,
                section: *section,
            },
        }
    }
}

/// The system's "reduce motion" setting, read once at startup.
#[derive(Resource, Default)]
struct ReducedMotion(bool);

#[derive(Component)]
struct GlowSpot(Section);

#[derive(Component)]
struct SelectionArrow;

#[derive(Component)]
struct SelectionHint;

#[derive(Component)]
struct PanelRoot;

fn setup_fishing(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let glow = materials.add(StandardMaterial {
        base_color: palette::WATER_GLOW.with_alpha(0.35),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for (index, section) in SECTIONS.into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("Glow: {}", section.object_name())),
            GlowSpot(section),
            Mesh3d(meshes.add(Cylinder::new(SPOT_RADIUS, 0.02))),
            MeshMaterial3d(glow.clone()),
            Transform::from_translation(SPOT_POSITIONS[index]),
        ));
    }

    let arrow = materials.add(StandardMaterial {
        base_color: palette::ARROW,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Name::new("Selection arrow"),
        SelectionArrow,
        Mesh3d(meshes.add(arrow_mesh())),
        MeshMaterial3d(arrow),
        Transform::from_translation(SPOT_POSITIONS[0] + Vec3::Y * ARROW_HEIGHT),
        Visibility::Hidden,
    ));
}

/// A small triangle pointing down, in the XY plane.
fn arrow_mesh() -> Mesh {
    let positions = vec![[0.0, -0.18, 0.0], [-0.13, 0.1, 0.0], [0.13, 0.1, 0.0]];
    let normals = vec![[0.0, 0.0, -1.0]; 3];
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(bevy::mesh::Indices::U32(vec![0, 1, 2]))
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        SelectionHint,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(palette::TEXT),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Percent(4.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
    ));
}

fn detect_reduced_motion(mut motion: ResMut<ReducedMotion>) {
    motion.0 = platform::prefers_reduced_motion();
}

fn select_spot(keys: Res<ButtonInput<KeyCode>>, mut selection: ResMut<Selection>) {
    if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
        selection.previous();
    }
    if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
        selection.next();
    }
}

fn move_arrow(
    time: Res<Time>,
    state: Res<GameState>,
    selection: Res<Selection>,
    mut arrows: Query<(&mut Transform, &mut Visibility), With<SelectionArrow>>,
) {
    let show = *state == GameState::Fishing;
    for (mut transform, mut visibility) in &mut arrows {
        *visibility = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let bob = if show {
            ARROW_BOB_HEIGHT
                * (time.elapsed_secs() / ARROW_BOB_PERIOD * std::f32::consts::TAU).sin()
        } else {
            0.0
        };
        transform.translation = SPOT_POSITIONS[selection.0] + Vec3::Y * (ARROW_HEIGHT + bob);
    }
}

fn queue_catch(
    keys: Res<ButtonInput<KeyCode>>,
    selection: Res<Selection>,
    mut pending: ResMut<PendingCatch>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        pending.0 = Some(SECTIONS[selection.0]);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy systems take one parameter per resource or query"
)]
fn begin_catch(
    mut commands: Commands,
    mut pending: ResMut<PendingCatch>,
    mut catch: ResMut<CatchState>,
    mut state: ResMut<GameState>,
    animations: Option<Res<FishermanAnimations>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(section) = pending.0 else {
        return;
    };
    // The fisherman (and so the catch animation) may still be loading.
    let Some(animations) = animations else {
        return;
    };
    pending.0 = None;

    for (mut player, mut transitions) in &mut players {
        let _ = transitions.play(&mut player, animations.catch, Duration::from_secs_f32(0.2));
    }

    let from = SPOT_POSITIONS[section.index()];
    let entity = sections::spawn_object(
        &mut commands,
        &mut meshes,
        &mut materials,
        section,
        Transform::from_translation(from).with_scale(Vec3::splat(OBJECT_SCALE)),
    );
    *catch = CatchState::Rising {
        entity,
        from,
        elapsed: 0.0,
        section,
    };
    *state = GameState::Viewing;
}

fn animate_catch(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut catch: ResMut<CatchState>,
    mut objects: Query<&mut Transform, With<SectionObject>>,
) {
    let current = catch.clone();
    let CatchState::Rising {
        entity,
        from,
        elapsed,
        section,
    } = current
    else {
        return;
    };
    let Ok(mut transform) = objects.get_mut(entity) else {
        return;
    };

    let elapsed = elapsed + time.delta_secs();
    let duration = if motion.0 {
        RISE_SECONDS_REDUCED
    } else {
        RISE_SECONDS
    };
    let t = (elapsed / duration).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    transform.translation = from.lerp(object_target(), eased);
    transform.rotation = Quat::from_rotation_y((1.0 - eased) * std::f32::consts::TAU);

    if t < 1.0 {
        *catch = CatchState::Rising {
            entity,
            from,
            elapsed,
            section,
        };
    } else {
        *catch = CatchState::Shown { entity, section };
    }
}

/// Where a caught object sits: in front of the camera, left of center.
fn object_target() -> Vec3 {
    let camera = scene::camera_transform();
    camera.translation + camera.rotation * Vec3::new(-OBJECT_LEFT, -OBJECT_DOWN, -OBJECT_DISTANCE)
}

fn spawn_panel(commands: &mut Commands, section: Section, language: Language) {
    let text = content::section_text(section, language);
    let panel = commands
        .spawn((
            Name::new("Section panel"),
            PanelRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(54.0),
                top: Val::Percent(8.0),
                width: Val::Percent(40.0),
                height: Val::Percent(84.0),
                padding: UiRect::all(Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(palette::PANEL_BACKGROUND),
        ))
        .id();

    let title = commands
        .spawn((
            Text::new(text.title),
            TextFont {
                font_size: FontSize::Px(36.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ))
        .id();
    let body = commands
        .spawn((
            Text::new(text.body),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ))
        .id();
    let hint = commands
        .spawn((
            Text::new(PANEL_HINT),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(palette::ARROW),
        ))
        .id();

    let mut children = vec![title, body];
    for button_language in content::LANGUAGES {
        let button = spawn_button(commands, button_language.label());
        commands.entity(button).observe(
            move |_: On<PointerClick>, mut language: ResMut<Language>| {
                *language = button_language;
            },
        );
        children.push(button);
    }
    children.push(hint);
    commands.entity(panel).add_children(&children);
}

/// Spawns a simple text button and returns its entity. The caller attaches
/// what the button does (an observer for [`PointerClick`]).
pub fn spawn_button(commands: &mut Commands, label: &str) -> Entity {
    let text = commands
        .spawn((
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ))
        .id();
    let button = commands
        .spawn((
            Node {
                padding: UiRect::all(Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::BUTTON_BACKGROUND),
        ))
        .id();
    commands.entity(button).add_children(&[text]);
    button
}

fn close_section(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut catch: ResMut<CatchState>,
    mut state: ResMut<GameState>,
    mut commands: Commands,
    objects: Query<Entity, With<SectionObject>>,
    animations: Option<Res<FishermanAnimations>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    if !matches!(*catch, CatchState::Shown { .. }) {
        return;
    }
    if !(keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Enter)) {
        return;
    }
    // The same press must not also start a new catch this frame.
    keys.clear_just_pressed(KeyCode::Enter);
    keys.clear_just_pressed(KeyCode::Escape);

    for entity in &objects {
        commands.entity(entity).despawn();
    }
    // The panel is removed by `sync_panel`, which owns its lifetime.
    *catch = CatchState::Idle;
    *state = GameState::Fishing;
    if let Some(animations) = animations {
        for (mut player, mut transitions) in &mut players {
            transitions
                .play(&mut player, animations.idle, Duration::from_secs_f32(0.3))
                .repeat();
        }
    }
}

fn cycle_language(keys: Res<ButtonInput<KeyCode>>, mut language: ResMut<Language>) {
    if keys.just_pressed(KeyCode::KeyL) {
        *language = language.next();
    }
}

fn update_hud(
    state: Res<GameState>,
    selection: Res<Selection>,
    language: Res<Language>,
    mut hints: Query<(&mut Text, &mut Visibility), With<SelectionHint>>,
    mut shown: Local<Option<(GameState, usize, Language)>>,
) {
    // A Local, not `is_changed`: another system may change these after this
    // one runs in the same frame, and the change flag would then be missed.
    let current = (*state, selection.0, *language);
    if *shown == Some(current) {
        return;
    }
    *shown = Some(current);
    let section = SECTIONS[selection.0];
    let title = content::section_text(section, *language).title;
    for (mut text, mut visibility) in &mut hints {
        *text = Text::new(format!("\u{25c0}  {title}  \u{25b6}      {FISHING_HINT}"));
        *visibility = if *state == GameState::Fishing {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn pulse_spots(
    time: Res<Time>,
    motion: Res<ReducedMotion>,
    mut spots: Query<(&GlowSpot, &mut Transform)>,
) {
    let pulse = if motion.0 {
        0.0
    } else {
        0.08 * (time.elapsed_secs() * 2.0).sin()
    };
    for (spot, mut transform) in &mut spots {
        let phase = spot.0.index() as f32 * 0.7;
        transform.scale = Vec3::splat(1.0 + pulse * (1.0 + phase.sin() * 0.2));
    }
}

/// Keeps exactly one panel on screen: shown with the latest language while a
/// catch is shown, removed otherwise. Converging from the state (instead of
/// reacting to change flags) avoids same-frame spawn/despawn races.
fn sync_panel(
    language: Res<Language>,
    catch: Res<CatchState>,
    panels: Query<Entity, With<PanelRoot>>,
    mut commands: Commands,
    mut shown: Local<Option<(Language, Option<Section>)>>,
) {
    let section = match &*catch {
        CatchState::Shown { section, .. } => Some(*section),
        _ => None,
    };
    let current = (*language, section);
    if *shown == Some(current) {
        return;
    }
    *shown = Some(current);
    for entity in &panels {
        commands.entity(entity).despawn();
    }
    if let Some(section) = section {
        spawn_panel(&mut commands, section, *language);
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = prefersReducedMotion, catch)]
        fn prefers_reduced_motion_js() -> Result<bool, JsValue>;
    }

    pub fn prefers_reduced_motion() -> bool {
        prefers_reduced_motion_js().unwrap_or(false)
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    pub fn prefers_reduced_motion() -> bool {
        false
    }
}
