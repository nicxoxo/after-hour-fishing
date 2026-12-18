//! Scene colors chosen by the owner. Add new ones here; don't invent colors.
//!
//! The dusk palette below is the owner's direction of 18 Dec 2026 ("psychedelic
//! beach, after hours"), given as starting values to retune, not a locked brand.

use bevy::color::Color;

// Sky, from the top down.
/// `#2A1A5E`: deep indigo violet, the top of the sky.
pub const SKY_TOP: Color = Color::srgb_u8(0x2A, 0x1A, 0x5E);
/// `#7B2D8B`: magenta violet, between the top and the horizon.
pub const SKY_MIDDLE: Color = Color::srgb_u8(0x7B, 0x2D, 0x8B);
/// `#F26D85`: coral pink at the horizon, echoing the display font.
pub const SKY_HORIZON: Color = Color::srgb_u8(0xF2, 0x6D, 0x85);

// Sun and light.
/// `#FFD94D`: warm cream yellow.
pub const SUN: Color = Color::srgb_u8(0xFF, 0xD9, 0x4D);
/// The sun's coral rim: the horizon coral.
pub const SUN_RIM: Color = SKY_HORIZON;
/// The low, warm key light: the setting sun's gold.
pub const SUNSET_LIGHT: Color = GOLD;
/// The cool fill in the shadows: violet, never grey or black.
pub const AMBIENT_VIOLET: Color = SKY_MIDDLE;

// Sea.
/// `#141033`: deep ink blue violet, far out.
pub const SEA_DEEP: Color = Color::srgb_u8(0x14, 0x10, 0x33);
/// `#1E4A6B`: teal violet near the shore.
pub const SEA_SHALLOW: Color = Color::srgb_u8(0x1E, 0x4A, 0x6B);

// Sand.
/// `#B97A8C`: muted mauve, wet, at the waterline.
pub const SAND_WET: Color = Color::srgb_u8(0xB9, 0x7A, 0x8C);
/// `#E0A3A8`: warm dusty pink, dry, above the waterline.
pub const SAND_DRY: Color = Color::srgb_u8(0xE0, 0xA3, 0xA8);
/// Darker violet for shadowed dips: the darkest sky color.
pub const SAND_SHADOW: Color = SKY_TOP;

// Accents.
/// `#F6F1E7`: cream, for UI text and foam.
pub const CREAM: Color = Color::srgb_u8(0xF6, 0xF1, 0xE7);
/// `#F2B880`: soft gold, for sparkles and glow.
pub const GOLD: Color = Color::srgb_u8(0xF2, 0xB8, 0x80);
/// Foam at the shoreline: cream.
pub const FOAM: Color = CREAM;

// UI.
/// Regular UI text: cream.
pub const TEXT: Color = CREAM;
/// Hint text and the selection arrow: soft gold.
pub const HINT_TEXT: Color = GOLD;

// TODO(owner palette): the UI surface colors below are neutral placeholders.
// Replace them here when the owner decides them; nothing else needs to change.

/// Placeholder: the dimming layer behind the welcome screen.
pub const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
/// Placeholder: the section text panel's background.
pub const PANEL_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// Placeholder: button fill.
pub const BUTTON_BACKGROUND: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);

/// A color as linear RGBA, for vertex colors.
pub fn linear(color: Color) -> [f32; 4] {
    let color = color.to_linear();
    [color.red, color.green, color.blue, color.alpha]
}

/// Linear-space interpolation between two palette colors.
pub fn mix(from: Color, to: Color, t: f32) -> [f32; 4] {
    let (from, to, t) = (linear(from), linear(to), t.clamp(0.0, 1.0));
    let mut out = [0.0; 4];
    for (index, value) in out.iter_mut().enumerate() {
        *value = from[index] + (to[index] - from[index]) * t;
    }
    out
}
