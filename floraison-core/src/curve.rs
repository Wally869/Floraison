//! Space curves as chains of coordinate frames.

use crate::{Mat4, Quat, Vec3};
use std::f32::consts::PI;
use std::ops::{Add, Mul, Sub};

/// A position and an orientation. Local +Y is the growth direction and local
/// +Z is the adaxial side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub position: Vec3,
    pub rotation: Quat,
}

impl Frame {
    pub const IDENTITY: Frame = Frame {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };

    /// Frame that grows along `direction`, with its +Z side as near to world
    /// up as possible. The roll is thus defined, which bilateral flowers need.
    /// For a vertical frame, +Z is away from the viewer (world -Z), which is
    /// the limit of a frame that leans toward the viewer.
    pub fn facing(position: Vec3, direction: Vec3) -> Self {
        let y = direction.normalize_or(Vec3::Y);
        let up = if y.y.abs() > 0.999 {
            Vec3::NEG_Z
        } else {
            Vec3::Y
        };
        let z = (up - y * up.dot(y)).normalize_or(Vec3::NEG_Z);
        let rotation = Quat::from_mat3(&glam::Mat3::from_cols(y.cross(z), y, z)).normalize();
        Self { position, rotation }
    }

    /// Growth direction in world space.
    pub fn direction(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }

    /// Transform a local point to world space.
    pub fn point(&self, local: Vec3) -> Vec3 {
        self.position + self.rotation * local
    }

    /// Compose with a child frame given in local coordinates.
    pub fn then(&self, child: &Frame) -> Frame {
        Frame {
            position: self.point(child.position),
            rotation: (self.rotation * child.rotation).normalize(),
        }
    }

    pub fn matrix(&self, scale: f32) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), self.rotation, self.position)
    }
}

/// Orientation of an organ on a vertical axis.
///
/// - `azimuth`: position around +Y, 0 = +X.
/// - `tilt`: 0 = along the axis, 90 degrees = horizontal, more = drooping.
///
/// The adaxial side faces the axis when upright and up when horizontal.
pub fn attach(azimuth: f32, tilt: f32) -> Quat {
    // At azimuth 0 the organ grows toward +X. Its adaxial side is then -X.
    Quat::from_rotation_y(-azimuth - PI / 2.0) * Quat::from_rotation_x(-tilt)
}

/// How an organ bends along its length. All values are zero for a straight one.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bend {
    /// Uniform curvature toward the adaxial side. 1 = half a turn.
    pub curl: f32,
    /// Extra curvature that concentrates at the tip. 1 = half a turn.
    pub tip_curl: f32,
    /// Sideways curvature in the organ plane. 1 = half a turn.
    pub lateral: f32,
    /// Rotation around the growth direction, in radians.
    pub twist: f32,
}

/// Build a spine of `steps + 1` frames that starts at the origin along +Y.
///
/// The curve is integrated from its curvature, so its arc length is always
/// `length`, whatever the bend.
pub fn bent_spine(length: f32, bend: &Bend, steps: usize) -> Vec<Frame> {
    let steps = steps.max(1);
    let dt = 1.0 / steps as f32;
    let ds = length * dt;
    let mut frame = Frame::IDENTITY;
    let mut frames = Vec::with_capacity(steps + 1);
    frames.push(frame);
    for i in 0..steps {
        let t = (i as f32 + 0.5) * dt;
        let curl = (bend.curl + bend.tip_curl * 3.0 * t * t) * PI * dt;
        // Half of the turn, then the step, then the other half.
        let half = Quat::from_rotation_x(curl * 0.5)
            * Quat::from_rotation_z(-bend.lateral * PI * dt * 0.5)
            * Quat::from_rotation_y(bend.twist * dt * 0.5);
        frame.rotation = (frame.rotation * half).normalize();
        frame.position += frame.direction() * ds;
        frame.rotation = (frame.rotation * half).normalize();
        frames.push(frame);
    }
    frames
}

/// Point at `t` in `[0, 1]` on the curve through `p[1]` and `p[2]`.
pub fn catmull_rom<T>(p: [T; 4], t: f32) -> T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    let (a, b) = ((p[2] - p[0]) * 0.5, (p[3] - p[1]) * 0.5);
    let d = p[1] - p[2];
    p[1] + (a + (d * -3.0 - a * 2.0 - b + (d * 2.0 + a + b) * t) * t) * t
}

/// Point at `t` in `[0, 1]` on the cubic Bezier curve with these control points.
pub fn bezier<T>(p: [T; 4], t: f32) -> T
where
    T: Copy + Add<Output = T> + Mul<f32, Output = T>,
{
    let s = 1.0 - t;
    p[0] * (s * s * s) + p[1] * (3.0 * s * s * t) + p[2] * (3.0 * s * t * t) + p[3] * (t * t * t)
}

/// Segment index and fraction of `value` in a sorted cumulative table.
pub(crate) fn locate(table: &[f32], value: f32) -> (usize, f32) {
    let i = table
        .partition_point(|&s| s < value)
        .clamp(1, table.len() - 1);
    let span = table[i] - table[i - 1];
    let k = if span > 1e-9 {
        (value - table[i - 1]) / span
    } else {
        0.0
    };
    (i - 1, k)
}

/// A 3D curve with an arc-length parameter and twist-free frames.
#[derive(Debug, Clone)]
pub struct Polyline {
    frames: Vec<Frame>,
    arc: Vec<f32>,
}

impl Polyline {
    pub fn from_frames(frames: Vec<Frame>) -> Self {
        assert!(frames.len() >= 2, "a polyline needs at least 2 points");
        let mut arc = Vec::with_capacity(frames.len());
        let mut total = 0.0;
        arc.push(0.0);
        for pair in frames.windows(2) {
            total += pair[0].position.distance(pair[1].position);
            arc.push(total);
        }
        Self { frames, arc }
    }

    /// Frames come from parallel transport. A Frenet frame would flip at each
    /// inflection point and is not defined on a straight line.
    pub fn from_points(points: &[Vec3]) -> Self {
        assert!(points.len() >= 2, "a polyline needs at least 2 points");
        let last = points.len() - 1;
        let tangent = |i: usize| {
            (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize_or(Vec3::Y)
        };
        let mut previous = Vec3::Y;
        let mut rotation = Quat::IDENTITY;
        let frames = points
            .iter()
            .enumerate()
            .map(|(i, &position)| {
                let t = tangent(i);
                rotation = (Quat::from_rotation_arc(previous, t) * rotation).normalize();
                previous = t;
                Frame { position, rotation }
            })
            .collect();
        Self::from_frames(frames)
    }

    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    pub fn length(&self) -> f32 {
        self.arc[self.arc.len() - 1]
    }

    /// Frame at the arc-length fraction `t` in `[0, 1]`.
    pub fn at(&self, t: f32) -> Frame {
        let (i, k) = locate(&self.arc, t.clamp(0.0, 1.0) * self.length());
        let (a, b) = (&self.frames[i], &self.frames[i + 1]);
        Frame {
            position: a.position.lerp(b.position, k),
            rotation: a.rotation.slerp(b.rotation, k),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spine_keeps_its_length() {
        let bend = Bend {
            curl: 0.6,
            tip_curl: -0.4,
            lateral: 0.2,
            twist: 1.0,
        };
        let line = Polyline::from_frames(bent_spine(3.0, &bend, 32));
        assert!((line.length() - 3.0).abs() < 1e-3);
    }

    #[test]
    fn curl_turns_toward_adaxial_side() {
        let bend = Bend {
            curl: 0.5,
            ..Default::default()
        };
        let tip = *bent_spine(1.0, &bend, 32).last().unwrap();
        assert!(tip.position.z > 0.0);
        // Half of a half turn: the tip grows along +Z.
        assert!(tip.direction().dot(Vec3::Z) > 0.999);
    }

    #[test]
    fn attach_matches_its_documentation() {
        for i in 0..8 {
            let azimuth = i as f32 * PI / 4.0;
            let outward = Vec3::new(azimuth.cos(), 0.0, azimuth.sin());
            let upright = attach(azimuth, 0.0);
            assert!((upright * Vec3::Y).dot(Vec3::Y) > 0.999);
            assert!((upright * Vec3::Z).dot(-outward) > 0.999);
            let flat = attach(azimuth, PI / 2.0);
            assert!((flat * Vec3::Y).dot(outward) > 0.999);
            assert!((flat * Vec3::Z).dot(Vec3::Y) > 0.999);
        }
    }

    #[test]
    fn facing_is_orthonormal_and_upright() {
        for d in [Vec3::Y, -Vec3::Y, Vec3::X, Vec3::new(0.3, -0.8, 0.2)] {
            let f = Frame::facing(Vec3::ZERO, d);
            assert!(f.direction().dot(d.normalize()) > 0.999, "{d}");
            assert!((f.rotation * Vec3::Z).y > -1e-4);
        }
    }

    #[test]
    fn polyline_samples_by_arc_length() {
        let line = Polyline::from_points(&[Vec3::ZERO, Vec3::Y, Vec3::Y * 4.0]);
        assert!((line.at(0.5).position - Vec3::Y * 2.0).length() < 1e-5);
        assert_eq!(line.at(0.0).position, Vec3::ZERO);
        assert_eq!(line.at(1.0).position, Vec3::Y * 4.0);
    }

    #[test]
    fn transported_frames_do_not_flip_on_an_s_curve() {
        let points: Vec<Vec3> = (0..40)
            .map(|i| {
                let y = i as f32 * 0.2;
                Vec3::new((y * 1.5).sin() * 0.5, y, 0.0)
            })
            .collect();
        for pair in Polyline::from_points(&points).frames().windows(2) {
            let (a, b) = (pair[0].rotation * Vec3::Z, pair[1].rotation * Vec3::Z);
            assert!(a.dot(b) > 0.9);
        }
    }
}
