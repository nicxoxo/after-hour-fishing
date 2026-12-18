//! Welcome overlay: dims the scene until the first input, with a language
//! switcher and direct links to each section (so the CV is one click away).
//!
//! TODO(owner content): the texts are placeholders; see `content.rs`.

use bevy::{picking::prelude::*, prelude::*};

use crate::{
    content::{self, Language},
    game::{self, GameState, PendingCatch, Selection},
    palette,
    sections::SECTIONS,
};

pub struct WelcomePlugin;

impl Plugin for WelcomePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (refresh_welcome, dismiss_welcome, welcome_shortcuts),
        );
    }
}

#[derive(Component)]
struct WelcomeRoot;

/// Rebuilds the overlay when the language changes, and removes it once the
/// player has left the welcome screen.
fn refresh_welcome(
    language: Res<Language>,
    state: Res<GameState>,
    roots: Query<Entity, With<WelcomeRoot>>,
    mut commands: Commands,
    mut shown: Local<Option<(Language, GameState)>>,
) {
    // A Local, not `is_changed`: the language may change after this system
    // runs in a frame, and a change flag would then be missed.
    let current = (*language, *state);
    if *shown == Some(current) {
        return;
    }
    *shown = Some(current);
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    if *state == GameState::Welcome {
        spawn_welcome(&mut commands, *language);
    }
}

fn spawn_welcome(commands: &mut Commands, language: Language) {
    let root = commands
        .spawn((
            Name::new("Welcome screen"),
            WelcomeRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(18.0),
                ..default()
            },
            // A true backdrop blur would need a post-process pass; this only
            // dims the scene. TODO(owner): see docs/QUESTIONS.md.
            BackgroundColor(palette::OVERLAY_BACKGROUND),
        ))
        .id();

    let welcome = content::welcome_text(language);
    let title = commands
        .spawn((
            Text::new(welcome.title),
            TextFont {
                font_size: FontSize::Px(56.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ))
        .id();
    let intro = commands
        .spawn((
            Text::new(welcome.intro),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(palette::TEXT),
        ))
        .id();

    let section_row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .id();
    let mut section_buttons = Vec::new();
    for section in SECTIONS {
        let label = content::section_text(section, language).title;
        let button = game::spawn_button(commands, label);
        commands.entity(button).observe(
            move |_: On<PointerClick>,
                  mut selection: ResMut<Selection>,
                  mut pending: ResMut<PendingCatch>,
                  mut state: ResMut<GameState>| {
                selection.0 = section.index();
                pending.0 = Some(section);
                *state = GameState::Fishing;
            },
        );
        section_buttons.push(button);
    }
    commands.entity(section_row).add_children(&section_buttons);

    let language_row = commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .id();
    let mut language_buttons = Vec::new();
    for button_language in content::LANGUAGES {
        let button = game::spawn_button(commands, button_language.label());
        commands.entity(button).observe(
            move |_: On<PointerClick>, mut language: ResMut<Language>| {
                *language = button_language;
            },
        );
        language_buttons.push(button);
    }
    commands
        .entity(language_row)
        .add_children(&language_buttons);

    let fallback = game::spawn_button(commands, "Plain HTML version");
    commands
        .entity(fallback)
        .observe(|_: On<PointerClick>| open_fallback_page());
    let hint = commands
        .spawn((
            Text::new("Enter: start fishing    A / D: choose    Enter: fish    L: language"),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(palette::HINT_TEXT),
        ))
        .id();

    commands
        .entity(root)
        .add_children(&[title, intro, section_row, language_row, fallback, hint]);
}

fn dismiss_welcome(mut keys: ResMut<ButtonInput<KeyCode>>, mut state: ResMut<GameState>) {
    if *state != GameState::Welcome {
        return;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        *state = GameState::Fishing;
        // The same press must not also fish.
        keys.clear_just_pressed(KeyCode::Enter);
        keys.clear_just_pressed(KeyCode::Space);
    }
}

/// Number keys jump straight to a section, like its button.
fn welcome_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<GameState>,
    mut selection: ResMut<Selection>,
    mut pending: ResMut<PendingCatch>,
) {
    if *state != GameState::Welcome {
        return;
    }
    const DIGITS: [KeyCode; 4] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    for (index, digit) in DIGITS.into_iter().enumerate() {
        if keys.just_pressed(digit) {
            selection.0 = index;
            pending.0 = Some(SECTIONS[index]);
            *state = GameState::Fishing;
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn open_fallback_page() {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = open, catch)]
        fn open(url: &str, target: &str) -> Result<JsValue, JsValue>;
    }

    let _ = open("fallback.html", "_blank");
}

#[cfg(not(target_arch = "wasm32"))]
fn open_fallback_page() {
    info!("Plain HTML version: fallback.html (served in the web build)");
}
