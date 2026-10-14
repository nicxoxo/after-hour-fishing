//! Scene colors chosen by the owner. Add new ones here; don't invent colors.

use bevy::color::Color;

/// `#C29194`
pub const SAND: Color = Color::srgb_u8(0xC2, 0x91, 0x94);
/// `#190C2A`
pub const WATER: Color = Color::srgb_u8(0x19, 0x0C, 0x2A);
/// `#2413B1`. Also the preloader's background (`index.html`, `preloader.js`).
pub const SKY: Color = Color::srgb_u8(0x24, 0x13, 0xB1);
/// `#C5D4D1`: the arrow over the selected glow on the water.
#[expect(dead_code, reason = "used by the fishing view in Phase 3")]
pub const ARROW: Color = Color::srgb_u8(0xC5, 0xD4, 0xD1);
/// `#FFFFFF`: the glow on the water marking each object.
#[expect(dead_code, reason = "used by the fishing view in Phase 3")]
pub const WATER_GLOW: Color = Color::srgb_u8(0xFF, 0xFF, 0xFF);
/// `#FFFFFF`: regular UI text.
#[expect(dead_code, reason = "used by the welcome screen and text panels")]
pub const TEXT: Color = Color::srgb_u8(0xFF, 0xFF, 0xFF);
