//! Stamen: a circle swept along an axis, with an ellipsoid anther
//! (paper section 5.1).

use crate::inner::Capsule;
use floraison_core::{bent_spine, lerp, smoothstep, Bend, Frame, Mat4, Mesh, Quat, Surface, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StamenParams {
    pub filament_length: f32,
    pub filament_radius: f32,
    /// Bend toward (+) or away from (-) the flower axis. 1 = half a turn.
    pub curl: f32,
    /// The same, but concentrated at the tip.
    pub tip_curl: f32,
    pub anther_length: f32,
    pub anther_width: f32,
    /// Angle between the anther and the filament, in degrees.
    pub anther_angle: f32,
    pub segments: u32,
    pub color: Vec3,
    pub anther_color: Vec3,
}

impl Default for StamenParams {
    fn default() -> Self {
        Self {
            filament_length: 1.5,
            filament_radius: 0.03,
            curl: 0.0,
            tip_curl: 0.0,
            anther_length: 0.25,
            anther_width: 0.1,
            anther_angle: 0.0,
            segments: 6,
            color: Vec3::new(0.9, 0.9, 0.7),
            anther_color: Vec3::new(0.85, 0.6, 0.15),
        }
    }
}

/// Steps along a filament or a style. A straight one needs only one.
pub(crate) fn spine_steps(bend: &Bend) -> usize {
    ((bend.curl.abs() + bend.tip_curl.abs()) * 16.0)
        .ceil()
        .clamp(1.0, 12.0) as usize
}

impl StamenParams {
    fn spine(&self) -> Vec<Frame> {
        let bend = Bend {
            curl: self.curl,
            tip_curl: self.tip_curl,
            ..Default::default()
        };
        bent_spine(self.filament_length, &bend, spine_steps(&bend))
    }

    /// Radius of the filament at `t`, 0 = base, 1 = tip.
    fn radius_at(&self, t: f32) -> f32 {
        self.filament_radius * (1.0 - 0.4 * t)
    }

    fn has_anther(&self) -> bool {
        self.anther_length > 0.0 && self.anther_width > 0.0
    }

    /// From anther space to stamen space.
    fn anther_pose(&self, spine: &[Frame]) -> Mat4 {
        spine[spine.len() - 1].matrix(1.0)
            * Mat4::from_quat(Quat::from_rotation_x(self.anther_angle.to_radians()))
    }

    /// Rough shape, to find contacts.
    pub(crate) fn capsules(&self) -> Vec<Capsule> {
        let spine = self.spine();
        let mut parts = Capsule::chain(&spine, |t| self.radius_at(t));
        if self.has_anther() {
            let pose = self.anther_pose(&spine);
            parts.push(Capsule::ellipsoid(
                pose.w_axis.truncate(),
                pose.y_axis.truncate(),
                self.anther_length,
                self.anther_width,
            ));
        }
        parts
    }
}

/// Generate a stamen that grows from the origin along +Y.
pub fn generate(params: &StamenParams) -> Mesh {
    let segments = params.segments.clamp(3, 24) as usize;
    let spine = params.spine();
    let mut mesh = Mesh::tube(&spine, segments, params.color, |t| params.radius_at(t))
        // The filament is pale at the base and takes the color of the anther.
        .shaded(|uv, color| {
            let pale = color.lerp(Vec3::ONE, 0.25 * (1.0 - smoothstep(uv.y / 0.5)));
            pale.lerp(params.anther_color, 0.35 * smoothstep((uv.y - 0.6) / 0.4))
        });
    if params.has_anther() {
        let radii = 0.5
            * Vec3::new(
                params.anther_width,
                params.anther_length,
                params.anther_width,
            );
        // Two pollen sacs with a furrow between them.
        let (segments, furrow) = if segments < 6 { (5, 0.0) } else { (8, 0.38) };
        let anther = Mesh::pod(radii, segments, params.anther_color, |angle, _| {
            1.0 - furrow * angle.sin().abs().powi(3)
        })
        .shaded(|uv, color| {
            let in_furrow = (uv.x * TAU).sin().abs().powi(3);
            color * lerp(1.12, 0.62, in_furrow) * lerp(0.85, 1.08, uv.y)
        })
        .made_of(Surface::Pollen);
        mesh.append_transformed(&anther, &params.anther_pose(&spine));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anther_sits_on_the_tip() {
        let params = StamenParams::default();
        let mesh = generate(&params);
        let top = mesh.positions.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((top - params.filament_length - params.anther_length * 0.5).abs() < 1e-3);
    }

    #[test]
    fn outward_curl_moves_the_tip_away_from_the_axis() {
        let mesh = generate(&StamenParams {
            curl: -0.5,
            ..Default::default()
        });
        assert!(mesh.positions.iter().map(|p| p.z).fold(0.0, f32::min) < -0.5);
    }
}
