//! Floraison core: the math and mesh primitives shared by all generators.
//!
//! Conventions used by every crate:
//! - World space is Y-up.
//! - An organ (petal, stamen, leaf, flower, ...) grows along its local **+Y**.
//!   Its upper / inner (adaxial) side faces local **+Z**.

pub use glam::{Mat4, Quat, Vec2, Vec3};

pub mod bspline;
pub mod curve;
pub mod mesh;
pub mod profile;
pub mod reconstruct;
pub mod skin;

pub use curve::{bent_spine, catmull_rom, Bend, Frame, Polyline};
pub use mesh::{Mesh, Surface};
pub use profile::Profile;

/// Golden angle in radians, the limit of the Fibonacci divergence angles.
pub const GOLDEN_ANGLE: f32 = 2.399_963_2;

/// Linear interpolation between two scalars.
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite step from 0 to 1, with `t` clamped to `[0, 1]`.
#[inline]
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Deterministic hash of `(seed, index)` to a float in `[-1, 1)`.
///
/// SplitMix64. The result is the same on native and on wasm32.
pub fn noise(seed: u32, index: u32) -> f32 {
    let mut z = (((seed as u64) << 32) | index as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 23) as f32 - 1.0
}

/// Smooth 3D noise in `[-1, 1]`, one bump per unit.
pub fn noise3(seed: u32, p: Vec3) -> f32 {
    let base = p.floor();
    let f = (p - base).to_array().map(smoothstep);
    let base = base.to_array().map(|c| c as i32 as u32);
    let mut sum = 0.0;
    for i in 0..8u32 {
        let (mut weight, mut hash) = (1.0, 0u32);
        for a in 0..3 {
            let side = i >> a & 1;
            weight *= if side == 1 { f[a] } else { 1.0 - f[a] };
            hash = (hash ^ base[a].wrapping_add(side)).wrapping_mul(0x0100_0193 + 2 * a as u32);
        }
        sum += weight * noise(seed, hash);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic_and_bounded() {
        for i in 0..1000 {
            let n = noise(42, i);
            assert!((-1.0..1.0).contains(&n));
            assert_eq!(n, noise(42, i));
        }
        assert_ne!(noise(1, 0), noise(2, 0));
    }

    #[test]
    fn noise_is_centered() {
        let mean = (0..10_000).map(|i| noise(7, i)).sum::<f32>() / 10_000.0;
        assert!(mean.abs() < 0.03, "mean = {mean}");
    }
}
