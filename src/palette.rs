//! Scene colors chosen by the owner. Add new ones here; don't invent colors.

use bevy::color::Color;

/// `#C29194`
pub const SAND: Color = Color::srgb_u8(0xC2, 0x91, 0x94);
/// `#190C2A`
pub const WATER: Color = Color::srgb_u8(0x19, 0x0C, 0x2A);
/// `#2413B1`. Also the preloader's background (`index.html`, `preloader.js`).
pub const SKY: Color = Color::srgb_u8(0x24, 0x13, 0xB1);
/// `#C5D4D1`: the arrow over the selected glow on the water.
pub const ARROW: Color = Color::srgb_u8(0xC5, 0xD4, 0xD1);
/// `#FFFFFF`: the glow on the water marking each object.
pub const WATER_GLOW: Color = Color::srgb_u8(0xFF, 0xFF, 0xFF);
/// `#FFFFFF`: regular UI text.
pub const TEXT: Color = Color::srgb_u8(0xFF, 0xFF, 0xFF);

// TODO(owner palette): the colors below are neutral placeholders, not the
// owner's. Replace them here when the UI palette arrives; nothing else needs
// to change.

/// Placeholder: the dimming layer behind the welcome screen.
pub const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
/// Placeholder: the section text panel's background.
pub const PANEL_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// Placeholder: button fill.
pub const BUTTON_BACKGROUND: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
