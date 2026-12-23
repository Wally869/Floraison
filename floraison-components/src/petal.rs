//! Petals, sepals, bracts and leaves (paper section 5.1).
//!
//! The paper builds a B-spline surface from an outline stroke, then moves the
//! control points with cross-section strokes. Here parameters replace the
//! strokes: the outline gives the width along the vein, `cup` is the stroke in
//! the u direction and [`Bend`] is the stroke in the v direction. `tip_curl`
//! is a local stroke near the tip.

use crate::stack::Sheet;
use floraison_core::bspline::Surface;
use floraison_core::{
    bent_spine, catmull_rom, lerp, noise, smoothstep, Bend, Mesh, Polyline, Vec3,
};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// Control net size. Rows are along the vein, columns are across it.
const ROWS: usize = 11;
const COLS: usize = 7;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PetalParams {
    /// Length along the vein.
    pub length: f32,
    /// Maximum width.
    pub width: f32,
    /// Width where the petal attaches.
    pub base_width: f32,
    /// Length of the two lobes beside the attachment as a fraction of `length`,
    /// as in a heart-shaped leaf.
    pub heart: f32,
    /// Position of the maximum width along the vein, 0 to 1.
    pub widest: f32,
    /// 0 = rounded tip, 1 = pointed tip.
    pub tip_sharpness: f32,
    /// Width left at the tip as a fraction of `width`. 0 closes the outline.
    pub tip_width: f32,
    /// Depth of the notch in the tip as a fraction of `length`. Needs `tip_width`.
    pub notch: f32,
    /// Depth of the teeth on the tip as a fraction of `length`. Needs `tip_width`.
    pub fringe: f32,
    /// Bend toward (+) or away from (-) the flower axis. 1 = half a turn.
    pub curl: f32,
    /// The same, but concentrated at the tip.
    pub tip_curl: f32,
    /// Cross-section curvature. 1 closes the petal into a tube.
    pub cup: f32,
    /// Fold along the central vein, 0 to 1.
    pub crease: f32,
    /// 1 = a pouch with a tip that turns up, as one half of a bleeding heart.
    pub pouch: f32,
    /// Sideways bend in the petal plane.
    pub lateral_curve: f32,
    /// Rotation of the tip around the vein, in degrees.
    pub twist: f32,
    /// Number of waves along each edge.
    pub ruffle_freq: f32,
    /// Height of the edge waves.
    pub ruffle_amp: f32,
    /// Grid cells along the vein.
    pub resolution: u32,
    /// Main color, sRGB.
    pub color: Vec3,
    /// Color at the attachment, blended over `base_extent`.
    pub color_base: Option<Vec3>,
    pub base_extent: f32,
    /// Color of the margin.
    pub color_edge: Option<Vec3>,
    /// Color of a stripe along the central vein.
    pub color_vein: Option<Vec3>,
    /// Color of spots in the lower part.
    pub color_spots: Option<Vec3>,
}

impl Default for PetalParams {
    fn default() -> Self {
        Self {
            length: 3.0,
            width: 1.2,
            base_width: 0.4,
            heart: 0.0,
            widest: 0.5,
            tip_sharpness: 0.4,
            tip_width: 0.0,
            notch: 0.0,
            fringe: 0.0,
            curl: 0.0,
            tip_curl: 0.0,
            cup: 0.0,
            crease: 0.0,
            pouch: 0.0,
            lateral_curve: 0.0,
            twist: 0.0,
            ruffle_freq: 0.0,
            ruffle_amp: 0.0,
            resolution: 14,
            color: Vec3::ONE,
            color_base: None,
            base_extent: 0.35,
            color_edge: None,
            color_vein: None,
            color_spots: None,
        }
    }
}

/// Position along the vein of the row fraction `v`. Rows are denser near the
/// tip, where the outline of a rounded petal turns quickly.
fn row_position(v: f32) -> f32 {
    1.0 - (1.0 - v).powf(1.5)
}

impl PetalParams {
    /// Default sepal: a short green petal.
    pub fn sepal() -> Self {
        Self {
            length: 1.2,
            width: 0.5,
            base_width: 0.35,
            widest: 0.35,
            tip_sharpness: 0.8,
            cup: 0.2,
            resolution: 8,
            color: Vec3::new(0.35, 0.55, 0.25),
            ..Self::default()
        }
    }

    /// The same petal with small random differences. `amount` is 0 to 1.
    pub fn varied(&self, amount: f32, seed: u32) -> Self {
        let mut p = self.clone();
        if amount <= 0.0 {
            return p;
        }
        let vary = |index: u32, range: f32| noise(seed, index) * range * amount;
        p.width *= 1.0 + vary(1, 0.2);
        p.widest = (p.widest + vary(2, 0.08)).clamp(0.05, 0.95);
        p.curl += vary(3, 0.12);
        p.tip_curl += vary(4, 0.22);
        p.lateral_curve += vary(5, 0.1);
        p.twist += vary(6, 22.0);
        // Even a flat petal is a little wavy.
        if p.ruffle_amp <= 0.0 {
            p.ruffle_freq = 1.6;
        }
        p.ruffle_freq *= 1.0 + vary(7, 0.35);
        p.ruffle_amp += 0.035 * amount * p.width;
        let light = 1.0 + vary(8, 0.14);
        p.color = (p.color * light).min(Vec3::ONE);
        p
    }

    /// All the colors that are set.
    pub(crate) fn colors_mut(&mut self) -> impl Iterator<Item = &mut Vec3> {
        [
            &mut self.color_base,
            &mut self.color_edge,
            &mut self.color_vein,
            &mut self.color_spots,
        ]
        .into_iter()
        .flatten()
        .chain([&mut self.color])
    }

    /// Outline width at `t` in `[0, 1]` along the vein.
    fn width_at(&self, t: f32) -> f32 {
        let widest = self.widest.clamp(0.05, 0.95);
        if t <= widest {
            // The lobes start at the attachment, so the blade is wide there.
            let lobes = 0.72 * self.width * smoothstep(5.0 * self.heart);
            let base = self.base_width.max(lobes);
            return lerp(base, self.width, (t / widest * PI * 0.5).sin());
        }
        let k = (t - widest) / (1.0 - widest);
        let sharp = self.tip_sharpness.clamp(0.0, 1.0);
        // An ellipse when rounded, near a straight taper when pointed.
        let taper = (1.0 - k.powf(lerp(2.4, 1.3, sharp)))
            .max(0.0)
            .powf(lerp(0.5, 1.1, sharp));
        self.width * lerp(self.tip_width.clamp(0.0, 1.0), 1.0, taper)
    }

    /// Longitudinal offset of the tip margin at `s` in `[-1, 1]` across, as a
    /// fraction of the length. Rounds the corners and cuts the notch.
    fn tip_offset(&self, s: f32) -> f32 {
        let corner = 0.3 * self.tip_width * self.width / self.length.max(1e-3);
        let notch = (1.0 - s.abs() / 0.6).max(0.0);
        -corner * s.powi(4) - self.notch * notch * notch.sqrt()
    }

    /// Point on a pouch. Two of these on opposite sides of the axis make a
    /// closed heart: the edges (`s` = -1 and 1) meet in the plane between them.
    fn pouch_at(&self, s: f32, t: f32) -> Vec3 {
        /// Distance from the axis, position along it, half thickness, and
        /// position of the edge. The last rows are the tip that turns up.
        const RIM: [[f32; 4]; 12] = [
            [0.02, 0.0, 0.02, 0.0],
            [0.17, -0.13, 0.11, 0.03],
            [0.36, -0.13, 0.17, 0.1],
            [0.5, 0.05, 0.2, 0.22],
            [0.48, 0.28, 0.2, 0.4],
            [0.36, 0.52, 0.17, 0.59],
            [0.2, 0.75, 0.12, 0.77],
            [0.1, 0.91, 0.08, 0.91],
            [0.1, 1.02, 0.08, 1.02],
            [0.2, 1.09, 0.1, 1.09],
            [0.33, 1.04, 0.08, 1.04],
            [0.39, 0.93, 0.01, 0.93],
        ];
        let last = RIM.len() - 1;
        let place = t.clamp(0.0, 1.0) * last as f32;
        let i = (place as usize).min(last - 1);
        let [out, along, thick, edge] = std::array::from_fn(|c| {
            let around = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)];
            catmull_rom(around.map(|row| RIM[row][c]), place - i as f32)
        });
        // The section is half an ellipse, and nearly flat on the tip.
        let (sin, cos) = (0.5 * PI * s).sin_cos();
        let round = lerp(cos, 1.0, 0.92 * smoothstep((place - 6.5) / 2.0));
        Vec3::new(
            self.width * thick * sin,
            self.length * lerp(edge, along, cos),
            -self.width * out.max(0.0) * round,
        )
    }

    fn color_at(&self, s: f32, t: f32) -> Vec3 {
        let mut color = self.color;
        if let Some(edge) = self.color_edge {
            let margin = s.abs().max(smoothstep((t - 0.6) / 0.4));
            color = color.lerp(edge, smoothstep((margin - 0.45) / 0.5));
        }
        if let Some(vein) = self.color_vein {
            let stripe = 1.0 - smoothstep(s.abs() / 0.45);
            color = color.lerp(vein, stripe * (1.0 - smoothstep((t - 0.6) / 0.4)));
        }
        if let Some(base) = self.color_base {
            color = base.lerp(color, smoothstep(t / self.base_extent.max(0.01) - 0.25));
        }
        color
    }

    /// The central vein, from the base to the tip.
    pub fn spine(&self) -> Polyline {
        let bend = Bend {
            curl: self.curl,
            tip_curl: self.tip_curl,
            lateral: self.lateral_curve,
            twist: self.twist.to_radians(),
        };
        Polyline::from_frames(bent_spine(self.length, &bend, 3 * ROWS))
    }

    /// Control net of the B-spline surface.
    fn control_net(&self) -> Vec<Vec3> {
        let spine = self.spine();
        // Total arc angle of the cross-section.
        let arc = self.cup.clamp(-1.0, 1.0) * TAU * 0.95;
        let fold = self.crease.clamp(0.0, 1.0) * 0.6;

        let mut net = Vec::with_capacity(ROWS * COLS);
        for row in 0..ROWS {
            let t = row_position(row as f32 / (ROWS - 1) as f32);
            let frame = spine.at(t);
            let width = self.width_at(t);
            for col in 0..COLS {
                let s = 2.0 * col as f32 / (COLS - 1) as f32 - 1.0;
                let half = 0.5 * width;
                let (x, z) = if arc.abs() < 1e-3 {
                    (half * s, 0.0)
                } else {
                    let radius = width / arc;
                    let angle = 0.5 * arc * s;
                    (radius * angle.sin(), radius * (1.0 - angle.cos()))
                };
                // The middle column is ahead, so that the attachment stays in place.
                let back = 1.0 - 1.227 * (1.0 - s.abs()).powi(2);
                let lobe = self.heart * back * (1.0 - t).powi(3);
                let y = self.length * (self.tip_offset(s) * t.powi(4) - lobe);
                net.push(frame.point(Vec3::new(x, y, z + half * fold * s.abs())));
            }
        }
        net
    }
}

/// Generate a petal that grows from the origin along +Y and faces +Z.
pub fn generate(params: &PetalParams) -> Mesh {
    generate_sheet(params, 0)
        .mesh()
        .made_of(floraison_core::Surface::of_blade(params.color))
}

/// Vertex grid of a petal. `seed` sets the phase of its waves.
pub(crate) fn generate_sheet(params: &PetalParams, seed: u32) -> Sheet {
    let rows = params.resolution.clamp(3, 64) as usize;
    // An even count keeps a vertex on the vein.
    let cols = (rows / 2 + 1).next_multiple_of(2);
    let offset = PI * noise(seed, 0);
    let surface = Surface {
        control: params.control_net(),
        nu: COLS,
        nv: ROWS,
    };
    let mut points = surface.sample(cols, rows);
    let stride = cols + 1;
    // Position of a vertex across the petal, -1 to 1, and along it, 0 to 1.
    let place = |i: usize| {
        let s = 2.0 * (i % stride) as f32 / cols as f32 - 1.0;
        (s, row_position((i / stride) as f32 / rows as f32))
    };
    if params.pouch > 0.0 {
        for (i, point) in points.iter_mut().enumerate() {
            let (s, t) = place(i);
            *point = point.lerp(params.pouch_at(s, t), params.pouch.min(1.0));
        }
    }

    // Waves and teeth have a higher frequency than the control net can carry.
    // Apply them to the sampled surface.
    if params.ruffle_amp > 0.0 && params.ruffle_freq > 0.0 {
        let flat = Mesh::from_grid(cols, rows, false, |c, r| {
            (points[r * stride + c], Vec3::ONE)
        });
        for (i, point) in points.iter_mut().enumerate() {
            let (s, t) = place(i);
            // Opposite phase on the two edges. The tip wave runs across it.
            let phase = params.ruffle_freq * TAU * (t + 0.35 * s * t) + offset;
            let weight = s.abs().powi(2).max(params.tip_width * t.powi(4)) * smoothstep(t * 2.0);
            // No wave where the outline closes to a point.
            let open = smoothstep(params.width_at(t) / (0.3 * params.width).max(1e-3));
            let weight = weight * open;
            *point += flat.normals[i] * (phase.sin() * params.ruffle_amp * weight);
        }
    }
    if params.fringe > 0.0 {
        // Every second column ends below the tip. Its rows move down with it,
        // so that the surface has no fold.
        let f = params.fringe.min(0.6);
        let power = (0.9 / f).min(6.0);
        let smooth = points.clone();
        for row in 1..=rows {
            let t = row_position(row as f32 / rows as f32);
            let below = 1.0 - (1.0 - (t - f * t.powf(power))).max(0.0).powf(1.0 / 1.5);
            let from = below.max(0.0) * rows as f32;
            let low = (from as usize).min(rows - 1);
            for col in (1..cols).step_by(2) {
                let at = |r: usize| smooth[r * stride + col];
                points[row * stride + col] = at(low).lerp(at(low + 1), from - low as f32);
            }
        }
    }

    let colors = (0..points.len())
        .map(|i| {
            let (s, t) = place(i);
            let color = params.color_at(s, t);
            match params.color_spots {
                Some(spots) if s.abs() < 0.9 && (0.08..0.72).contains(&t) => {
                    let dark = noise(seed.wrapping_add(i as u32), 5) > 0.3 + 0.5 * t;
                    color.lerp(spots, if dark { 0.85 } else { 0.0 })
                }
                _ => color,
            }
        })
        .collect();
    Sheet {
        points,
        colors,
        cols,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width_near(mesh: &Mesh, y: f32) -> f32 {
        let xs = mesh.positions.iter().filter(|p| (p.y - y).abs() < 0.15);
        let (low, high) = xs.fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
        high - low
    }

    #[test]
    fn pouch_stays_on_its_side_of_the_axis() {
        let p = PetalParams {
            pouch: 1.0,
            width: 3.0,
            ..Default::default()
        };
        let mesh = generate(&p);
        assert!(mesh.positions.iter().all(|p| p.z <= 1e-4));
        let far = mesh.positions.iter().map(|p| p.z).fold(0.0, f32::min);
        assert!(far < -1.3);
    }

    #[test]
    fn fringe_cuts_teeth_into_the_tip() {
        let p = PetalParams {
            tip_width: 0.8,
            fringe: 0.3,
            ..Default::default()
        };
        let sheet = generate_sheet(&p, 0);
        let column = |c: usize| (0..=sheet.rows).map(move |r| r * (sheet.cols + 1) + c);
        let heights = |c: usize| column(c).map(|i| sheet.points[i].y).collect::<Vec<_>>();
        let (tooth, gap) = (heights(2), heights(3));
        assert!(tooth[sheet.rows] - gap[sheet.rows] > 0.2 * p.length);
        assert!(gap.windows(2).all(|w| w[1] >= w[0]));
    }

    #[test]
    fn heart_leaf_has_two_lobes_behind_its_base() {
        let leaf = PetalParams {
            heart: 0.25,
            width: 2.6,
            widest: 0.3,
            ..Default::default()
        };
        let mesh = generate(&leaf);
        for side in [-1.0, 1.0] {
            let lobe = mesh.positions.iter().filter(|p| p.x * side > 0.4);
            assert!(lobe.map(|p| p.y).fold(f32::MAX, f32::min) < -0.4);
        }
        // The attachment does not move.
        let base = mesh.positions.iter().filter(|p| p.x.abs() < 1e-3);
        assert!(base.map(|p| p.y).fold(f32::MAX, f32::min).abs() < 1e-3);
    }

    #[test]
    fn faces_the_adaxial_side() {
        let mesh = generate(&PetalParams::default());
        assert!(mesh.normals.iter().all(|n| n.z > 0.99));
    }

    #[test]
    fn sharp_tip_is_narrower_than_rounded_tip() {
        // Guards against the inverted parameter of the first version.
        let make = |tip_sharpness| {
            generate(&PetalParams {
                tip_sharpness,
                resolution: 40,
                ..Default::default()
            })
        };
        assert!(width_near(&make(1.0), 2.7) < 0.7 * width_near(&make(0.0), 2.7));
    }

    #[test]
    fn closed_outline_ends_in_a_point() {
        let mesh = generate(&PetalParams::default());
        let tip = mesh.positions[mesh.vertex_count() - 1];
        assert!((tip - Vec3::Y * 3.0).length() < 1e-3, "tip at {tip}");
    }

    #[test]
    fn positive_curl_bends_inward_and_negative_outward() {
        for curl in [0.4, -0.4] {
            let mesh = generate(&PetalParams {
                curl,
                ..Default::default()
            });
            let tip = mesh.positions[mesh.vertex_count() - 1];
            assert_eq!(tip.z > 0.0, curl > 0.0);
        }
    }

    #[test]
    fn notch_lowers_the_middle_of_the_tip() {
        let mesh = generate(&PetalParams {
            tip_width: 0.6,
            notch: 0.2,
            resolution: 20,
            ..Default::default()
        });
        let high = mesh.positions.iter().map(|p| p.y).fold(0.0, f32::max);
        let middle = mesh.positions[mesh.vertex_count() - 1 - 6];
        assert!(middle.x.abs() < 1e-3);
        assert!(middle.y < high - 0.2);
    }

    #[test]
    fn extreme_parameters_stay_finite() {
        let mesh = generate(&PetalParams {
            curl: 2.0,
            tip_curl: -2.0,
            cup: 1.0,
            crease: 1.0,
            twist: 360.0,
            lateral_curve: 1.0,
            ruffle_freq: 12.0,
            ruffle_amp: 0.5,
            fringe: 0.3,
            tip_width: 1.0,
            widest: 1.0,
            resolution: 0,
            ..Default::default()
        });
        assert!(mesh.positions.iter().all(|p| p.is_finite()));
        assert!(mesh.normals.iter().all(|n| (n.length() - 1.0).abs() < 1e-3));
    }
}
