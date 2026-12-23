//! 2D stroke to 3D curve (paper section 5.2, figure 12).
//!
//! The stroke is completed with a depth, so that the curvature is constant
//! along the axis: `x''^2 + z''^2 = const`. A sine becomes a helix. The paper
//! uses a stroke `x(y)`. Here the parameter is the length along the stroke, so
//! that it can also go down.

use crate::{Vec2, Vec3};

/// Width of the smoothing filter as a fraction of the stroke. The curvature of
/// a line that is drawn by hand is mostly the tremor of the hand.
const SMOOTHING: f32 = 0.035;

/// Reconstruct a 3D curve from a stroke drawn in the XY plane.
///
/// The result has `count` points with a uniform step along the stroke. Its XY
/// part is the stroke, for all values of `depth`. The first and last points
/// keep `z = 0`. `depth` scales the rest: 0 = flat, 1 = constant curvature.
pub fn reconstruct(stroke: &[Vec2], count: usize, depth: f32) -> Vec<Vec3> {
    let points = smooth(&resample(stroke, count.max(4)));
    let n = points.len();
    let step = points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>() / (n - 1) as f32;
    if depth <= 0.0 || step <= 1e-6 {
        return points.iter().map(|p| p.extend(0.0)).collect();
    }

    // Slope away from the line between the ends, and curvature.
    let across = (points[n - 1] - points[0]).normalize_or(Vec2::Y).perp();
    let slopes: Vec<f32> = (0..n)
        .map(|i| across.dot(points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)]))
        .collect();
    let bends: Vec<f32> = (0..n)
        .map(|i| {
            let i = i.clamp(1, n - 2);
            (points[i + 1] - 2.0 * points[i] + points[i - 1]).length() / (step * step)
        })
        .collect();

    // The constant is the largest bend. Then |z''| = sqrt(const^2 - bend^2).
    let limit = bends.iter().copied().fold(0.0, f32::max);
    let mut sign = 1.0;
    let mut z = vec![0.0; n];
    let mut slope = 0.0;
    let mut previous = 0.0;
    for i in 0..n {
        // The sign of z'' changes where the slope crosses zero.
        if i > 0 && slopes[i] * slopes[i - 1] < 0.0 {
            sign = -sign;
        }
        let bend = sign * (limit * limit - bends[i] * bends[i]).max(0.0).sqrt();
        if i == 0 {
            previous = bend;
            continue;
        }
        let next_slope = slope + 0.5 * (previous + bend) * step;
        z[i] = z[i - 1] + 0.5 * (slope + next_slope) * step;
        slope = next_slope;
        previous = bend;
    }

    // Choose the initial slope so that the last z is also zero.
    let end = z[n - 1];
    points
        .iter()
        .enumerate()
        .map(|(i, p)| p.extend(depth * (z[i] - end * i as f32 / (n - 1) as f32)))
        .collect()
}

/// Remove the tremor of the hand. The ends stay in place.
fn smooth(points: &[Vec2]) -> Vec<Vec2> {
    let last = points.len() as isize - 1;
    let sigma = SMOOTHING * last as f32;
    let reach = (3.0 * sigma).ceil() as isize;
    // Past an end, the stroke continues as its own point reflection.
    let at = |i: isize| match i {
        i if i < 0 => 2.0 * points[0] - points[(-i).min(last) as usize],
        i if i > last => 2.0 * points[last as usize] - points[(2 * last - i).max(0) as usize],
        i => points[i as usize],
    };
    (0..=last)
        .map(|i| {
            let mut sum = Vec2::ZERO;
            let mut total = 0.0;
            for k in -reach..=reach {
                let weight = (-0.5 * (k as f32 / sigma).powi(2)).exp();
                sum += weight * at(i + k);
                total += weight;
            }
            sum / total
        })
        .collect()
}

/// Resample to a uniform step along the stroke.
fn resample(stroke: &[Vec2], count: usize) -> Vec<Vec2> {
    let mut arc = vec![0.0];
    for w in stroke.windows(2) {
        arc.push(arc[arc.len() - 1] + w[0].distance(w[1]));
    }
    let length = arc[arc.len() - 1];
    if stroke.len() < 2 || length <= 1e-6 {
        let start = stroke.first().copied().unwrap_or(Vec2::ZERO);
        return vec![start; count];
    }
    (0..count)
        .map(|i| {
            let s = length * i as f32 / (count - 1) as f32;
            let k = arc.partition_point(|a| *a < s).clamp(1, stroke.len() - 1);
            let span = (arc[k] - arc[k - 1]).max(1e-9);
            stroke[k - 1].lerp(stroke[k], ((s - arc[k - 1]) / span).min(1.0))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn straight_stroke_stays_straight() {
        let stroke = [Vec2::ZERO, Vec2::new(0.5, 1.0), Vec2::new(1.0, 2.0)];
        for p in reconstruct(&stroke, 32, 1.0) {
            assert!(p.z.abs() < 0.02, "z = {}", p.z);
        }
    }

    #[test]
    fn sine_becomes_a_helix() {
        let stroke: Vec<Vec2> = (0..=400)
            .map(|i| {
                let y = i as f32 / 400.0 * 2.0 * TAU;
                Vec2::new(y.sin(), y)
            })
            .collect();
        let curve = reconstruct(&stroke, 200, 1.0);
        assert!(curve[0].z.abs() < 1e-4);
        assert!(curve[199].z.abs() < 1e-3);
        // Paper figure 12: the depth has the same amplitude as the stroke.
        let (low, high) = curve
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.z), h.max(p.z)));
        assert!((1.6..2.6).contains(&(high - low)), "range {}", high - low);
    }

    #[test]
    fn trembling_hand_has_nearly_no_effect() {
        let line = |tremor: f32| -> Vec<Vec2> {
            (0..40)
                .map(|i| {
                    let t = i as f32 / 39.0;
                    let shake = Vec2::new(crate::noise(1, i), crate::noise(2, i));
                    Vec2::new(90.0 * t * t, 180.0 * t) + tremor * shake
                })
                .collect()
        };
        let clean = reconstruct(&line(0.0), 48, 0.0);
        let rough = reconstruct(&line(1.5), 48, 0.0);
        for (a, b) in clean.iter().zip(&rough) {
            assert!(a.distance(*b) < 4.0, "{a} and {b}");
        }
    }

    #[test]
    fn drooping_stroke_keeps_its_shape() {
        let arch: Vec<Vec2> = (0..=40)
            .map(|i| {
                let (sin, cos) = (i as f32 / 40.0 * 2.6).sin_cos();
                Vec2::new(1.0 - cos, sin)
            })
            .collect();
        let curve = reconstruct(&arch, 48, 0.0);
        let top = curve.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!(top > 0.95, "top {top}");
        assert!(curve[47].distance(arch[40].extend(0.0)) < 1e-3);
        assert!(curve.iter().all(|p| p.z == 0.0));
    }

    #[test]
    fn degenerate_strokes_do_not_panic() {
        for stroke in [vec![], vec![Vec2::ZERO], vec![Vec2::Y, Vec2::ZERO]] {
            assert!(reconstruct(&stroke, 8, 1.0).iter().all(|p| p.is_finite()));
        }
    }
}
