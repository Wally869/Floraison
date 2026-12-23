//! Connate petals: one tube, bell, trumpet or crown.
//!
//! The paper lists connate petals ("Up") in the floral diagram but does not
//! model them. A lobed surface of revolution covers most of these flowers.

use floraison_core::mesh::unit_ring;
use floraison_core::{lerp, noise, smoothstep, Mesh, Surface, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TubeParams {
    /// Attachment radius on the floral diagram, 0 = apex, 1 = base rim.
    pub radius: f32,
    /// Length along the axis.
    pub length: f32,
    pub base_radius: f32,
    /// Radius of the body, reached at half of the length.
    pub throat_radius: f32,
    /// Radius of the opening.
    pub mouth_radius: f32,
    /// How far the rim rolls outward and down, 0 to 1.
    pub rim_curl: f32,
    /// Number of lobes, the number of fused petals.
    pub lobes: u32,
    /// Depth of the cuts between lobes as a fraction of the length.
    pub lobe_depth: f32,
    /// 0 = rounded lobes, 1 = pointed lobes.
    pub lobe_sharpness: f32,
    /// Waves on the rim.
    pub ruffle_freq: f32,
    pub ruffle_amp: f32,
    /// Grid cells along the axis.
    pub resolution: u32,
    /// Color of the lobes, sRGB.
    pub color: Vec3,
    /// Color of the lower part.
    pub color_throat: Vec3,
    /// Fraction of the length that `color_throat` covers.
    pub throat_extent: f32,
    /// Color of a stripe from the throat to the tip of each lobe: a star.
    pub color_star: Option<Vec3>,
    /// Color of the rim.
    pub color_rim: Option<Vec3>,
    /// Color of the inner side.
    pub color_inside: Option<Vec3>,
    /// Color of spots on the inner side. Needs `color_inside`.
    pub color_spots: Option<Vec3>,
}

impl Default for TubeParams {
    fn default() -> Self {
        Self {
            radius: 0.5,
            length: 2.0,
            base_radius: 0.2,
            throat_radius: 0.5,
            mouth_radius: 0.9,
            rim_curl: 0.1,
            lobes: 5,
            lobe_depth: 0.2,
            lobe_sharpness: 0.4,
            ruffle_freq: 0.0,
            ruffle_amp: 0.0,
            resolution: 12,
            color: Vec3::new(0.55, 0.45, 0.85),
            color_throat: Vec3::new(0.9, 0.9, 0.8),
            throat_extent: 0.3,
            color_star: None,
            color_rim: None,
            color_inside: None,
            color_spots: None,
        }
    }
}

impl TubeParams {
    /// All the colors that are set.
    pub(crate) fn colors_mut(&mut self) -> impl Iterator<Item = &mut Vec3> {
        [
            &mut self.color_star,
            &mut self.color_rim,
            &mut self.color_inside,
            &mut self.color_spots,
        ]
        .into_iter()
        .flatten()
        .chain([&mut self.color, &mut self.color_throat])
    }
}

/// Generate a tube around +Y with its base at the origin.
pub fn generate(params: &TubeParams) -> Mesh {
    let rows = params.resolution.clamp(4, 48) as usize;
    let lobes = params.lobes.clamp(1, 24) as usize;
    // An even number of columns per lobe puts a vertex on each tip and cut.
    // Each wave needs 4 columns, or it aliases.
    let wanted = (3 * rows).max((4.0 * params.ruffle_freq.clamp(0.0, 40.0)) as usize);
    let per_lobe = wanted.div_ceil(lobes).next_multiple_of(2).max(4);
    let segments = (lobes * per_lobe).max(12);
    let ring = unit_ring(segments);
    let exponent = lerp(0.45, 1.6, params.lobe_sharpness.clamp(0.0, 1.0));
    let cut = params.lobe_depth.clamp(0.0, 0.95);

    let point = |col: usize, row: usize, inside: bool| {
        let angle = (col % segments) as f32 / segments as f32 * TAU;
        let lobe = (0.5 * lobes as f32 * angle).cos().abs().powf(exponent);
        // The cuts shorten the profile, so that the lobes stay on its surface.
        let end = 1.0 - cut * (1.0 - lobe);
        let t = row as f32 / rows as f32 * end;

        let body = lerp(
            params.base_radius,
            params.throat_radius,
            (t * PI).min(PI * 0.5).sin(),
        );
        let flare = smoothstep((t - 0.4) / 0.6);
        let flare = flare * flare;
        let roll = params.rim_curl * ((t - 0.55) / 0.45).max(0.0).powi(2);
        let wave = (params.ruffle_freq * angle).sin() * params.ruffle_amp * t.powi(4);
        // The two sides meet at the rim.
        let wall = if inside {
            0.02 * params.length * (1.0 - t.powi(6))
        } else {
            0.0
        };
        let radius = lerp(body, params.mouth_radius, flare) + roll * 0.25 * params.length;
        let radius = (radius - wall).max(0.2 * params.base_radius);
        let y = params.length * (t - roll * 0.6) + wave;

        let extent = params.throat_extent.max(0.01);
        let mut color = params
            .color_throat
            .lerp(params.color, smoothstep((t - 0.5 * extent) / extent));
        let outward = smoothstep((t - 0.35) / 0.5);
        if let Some(star) = params.color_star {
            // It is narrower at the end, and starts at the throat color.
            let middle = (0.5 * lobes as f32 * angle).cos().abs();
            let stripe = smoothstep((middle - lerp(0.6, 0.9, outward)) / 0.12);
            color = color.lerp(star, stripe * smoothstep((t - 0.5 * extent) / extent));
        }
        if let (true, Some(lining)) = (inside, params.color_inside) {
            color = lining.lerp(color, 0.75 * smoothstep((t - 0.75) / 0.25));
            if let Some(spots) = params.color_spots {
                let place = noise(col as u32 % segments as u32, 31 + 97 * row as u32);
                let area = (0.3..0.93).contains(&t);
                if area && place > 0.45 {
                    color = color.lerp(spots, 0.85);
                }
            }
        }
        if let Some(rim) = params.color_rim {
            color = color.lerp(rim, smoothstep((row as f32 / rows as f32 - 0.8) / 0.12));
        }
        let d = ring[col];
        (Vec3::new(radius * d.x, y, radius * d.y), color)
    };
    let mut mesh = Mesh::from_grid(segments, rows, true, |c, r| point(c, r, false));
    if params.color_inside.is_some() {
        mesh.append(&Mesh::from_grid(segments, rows, true, |c, r| {
            point(c, r, true)
        }));
    }
    mesh.made_of(Surface::Petal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaches_mouth_radius_and_length() {
        let mesh = generate(&TubeParams {
            rim_curl: 0.0,
            ..Default::default()
        });
        let radius = |p: &Vec3| p.x.hypot(p.z);
        let widest = mesh.positions.iter().map(radius).fold(0.0, f32::max);
        let top = mesh.positions.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((widest - 0.9).abs() < 1e-3);
        assert!((top - 2.0).abs() < 1e-3);
    }

    #[test]
    fn lining_is_inside_and_has_its_own_color() {
        let outer = generate(&TubeParams::default());
        let both = generate(&TubeParams {
            color_inside: Some(Vec3::X),
            ..Default::default()
        });
        let n = outer.vertex_count();
        assert_eq!(both.vertex_count(), 2 * n);
        // In the middle of the tube.
        let i = n / 2;
        let radius = |p: Vec3| p.x.hypot(p.z);
        assert!(radius(both.positions[n + i]) < radius(both.positions[i]));
        assert!(both.colors[n + i].x > both.colors[i].x);
    }

    #[test]
    fn lobes_cut_the_rim() {
        let mesh = generate(&TubeParams {
            lobe_depth: 0.5,
            rim_curl: 0.0,
            ..Default::default()
        });
        let stride = mesh.vertex_count() / 13; // 12 rows
        let rim = &mesh.positions[mesh.vertex_count() - stride..];
        let low = rim.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((low - 1.0).abs() < 1e-3, "cut at {low}");
    }
}
