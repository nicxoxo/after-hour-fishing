//! Small shared helpers for the procedural scenery.

/// Deterministic pseudo-random value in 0..1 for an index and a channel.
pub fn hash(index: u32, channel: u32) -> f32 {
    let mut h = index
        .wrapping_mul(0x8DA6_B343)
        .wrapping_add(channel.wrapping_mul(0xCB1A_B31F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1 << 24) as f32
}

/// Smooth Hermite interpolation at `x` between `edge0` (0) and `edge1` (1).
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
