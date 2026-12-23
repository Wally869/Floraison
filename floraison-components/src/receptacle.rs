//! Receptacle: the surface of revolution that carries all organs.

use floraison_core::mesh::unit_ring;
use floraison_core::{lerp, noise, smoothstep, Mesh, Profile, Surface, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

const SIDE_SAMPLES: usize = 10;
const DOME_SAMPLES: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReceptacleParams {
    /// Height of the side wall.
    pub height: f32,
    pub base_radius: f32,
    pub bulge_radius: f32,
    pub top_radius: f32,
    /// Position of the bulge along the height, 0 to 1.
    pub bulge_position: f32,
    /// Height of the cap over the top rim. 0 = flat disc, negative = hollow.
    pub dome: f32,
    pub segments: u32,
    pub color: Vec3,
    /// Color of the stalk below. The generator sets it from the inflorescence.
    #[serde(skip)]
    pub stalk_color: Option<Vec3>,
}

impl Default for ReceptacleParams {
    fn default() -> Self {
        Self {
            height: 0.6,
            base_radius: 0.12,
            bulge_radius: 0.3,
            top_radius: 0.22,
            bulge_position: 0.6,
            dome: 0.08,
            segments: 16,
            color: Vec3::new(0.45, 0.62, 0.3),
            stalk_color: None,
        }
    }
}

impl ReceptacleParams {
    /// Profile from the apex to the base rim. The mesh and the organ placement
    /// both use it, so that they cannot disagree.
    pub fn profile(&self) -> Profile {
        let dome = (0..DOME_SAMPLES).map(|i| {
            let (sin, cos) = (i as f32 / DOME_SAMPLES as f32 * PI * 0.5).sin_cos();
            Vec2::new(self.top_radius * sin, self.height + self.dome * cos)
        });
        // Cubic Bezier from the top rim to the base rim.
        let controls = [
            Vec2::new(self.top_radius, self.height),
            Vec2::new(self.bulge_radius, self.height * self.bulge_position),
            Vec2::new(
                self.base_radius + (self.bulge_radius - self.base_radius) * 0.3,
                self.height * 0.2,
            ),
            Vec2::new(self.base_radius, 0.0),
        ];
        let side = (0..=SIDE_SAMPLES).map(|i| {
            let t = i as f32 / SIDE_SAMPLES as f32;
            let s = 1.0 - t;
            controls[0] * (s * s * s)
                + controls[1] * (3.0 * s * s * t)
                + controls[2] * (3.0 * s * t * t)
                + controls[3] * (t * t * t)
        });
        Profile::new(dome.chain(side).collect())
    }
}

/// Generate the receptacle with its base on the origin.
pub fn generate(params: &ReceptacleParams) -> Mesh {
    let mut points = params.profile().points().to_vec();
    points.reverse();
    let segments = params.segments.clamp(4, 64) as usize;
    if segments < 10 {
        // The rows follow the detail too.
        let step = if segments < 6 { 5 } else { 3 };
        let last = points.len() - 1;
        let mut i = 0;
        points.retain(|_| {
            i += 1;
            (i - 1) % step == 0 || i - 1 == last
        });
    }
    let rows = points.len() - 1;
    let ring = unit_ring(segments);
    let top = params.height + params.dome;
    let from = params.stalk_color.unwrap_or(params.color);
    let mesh = Mesh::from_grid(segments, rows, true, |col, row| {
        let (p, d) = (points[row], ring[col]);
        let up = (p.y / top.max(1e-3)).clamp(0.0, 1.0);
        // Low ribs run up from the stalk. The base fits the stalk.
        let rib = (5.0 * d.y.atan2(d.x)).cos() * 0.05 * (4.0 * up * (1.0 - up));
        let r = p.x * (1.0 + rib);
        let spot = 0.08 * noise((col % segments) as u32, row as u32);
        let light = lerp(0.88, 1.08, up) + spot + 1.5 * rib;
        let color = from.lerp(params.color, smoothstep(up / 0.55)) * light;
        (
            Vec3::new(r * d.x, p.y, r * d.y),
            color.clamp(Vec3::ZERO, Vec3::ONE),
        )
    });
    // A green one is the end of the stalk.
    mesh.made_of(match Surface::of_blade(params.color) {
        Surface::Leaf => Surface::Stem,
        _ => Surface::Smooth,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_runs_from_apex_to_base() {
        let params = ReceptacleParams::default();
        let profile = params.profile();
        let (apex, base) = (profile.at(0.0), profile.at(1.0));
        assert_eq!(apex.x, 0.0);
        assert!((apex.y - params.height - params.dome).abs() < 1e-5);
        assert!((base - Vec2::new(params.base_radius, 0.0)).length() < 1e-5);
    }

    #[test]
    fn mesh_is_closed_at_the_top() {
        let mesh = generate(&ReceptacleParams::default());
        let top = mesh.positions.iter().max_by(|a, b| a.y.total_cmp(&b.y));
        assert!(top.unwrap().x.abs() < 1e-5);
    }
}
