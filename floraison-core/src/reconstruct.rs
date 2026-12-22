//! 2D stroke to 3D curve (paper section 5.2, figure 12).
//!
//! The stroke `x(y)` is completed with a depth `z(y)` so that the curvature is
//! constant along the axis: `x''^2 + z''^2 = const`. A sine becomes a helix.

use crate::{Vec2, Vec3};

/// Reconstruct a 3D curve from a stroke drawn in the XY plane.
///
/// The stroke is resampled to `count` points with a uniform step in `y`, so it
/// must go up. The first and last points keep `z = 0`.
pub fn reconstruct(stroke: &[Vec2], count: usize) -> Vec<Vec3> {
    let points = resample(stroke, count.max(4));
    let n = points.len();
    let dy = (points[n - 1].y - points[0].y) / (n - 1) as f32;
    if dy <= 1e-6 {
        return points.iter().map(|p| p.extend(0.0)).collect();
    }

    let x = |i: usize| points[i].x;
    let first: Vec<f32> = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1));
            (x(b) - x(a)) / ((b - a) as f32 * dy)
        })
        .collect();
    let second: Vec<f32> = (0..n)
        .map(|i| {
            let i = i.clamp(1, n - 2);
            (x(i + 1) - 2.0 * x(i) + x(i - 1)) / (dy * dy)
        })
        .collect();

    // The constant is the largest x''^2. Then |z''| = sqrt(const - x''^2).
    let limit = second.iter().map(|d| d * d).fold(0.0, f32::max);
    let mut sign = 1.0;
    let mut z = vec![0.0; n];
    let mut slope = 0.0;
    let mut previous = 0.0;
    for i in 0..n {
        // The sign of z'' changes where x' crosses zero.
        if i > 0 && first[i] * first[i - 1] < 0.0 {
            sign = -sign;
        }
        let depth = sign * (limit - second[i] * second[i]).max(0.0).sqrt();
        if i == 0 {
            previous = depth;
            continue;
        }
        let next_slope = slope + 0.5 * (previous + depth) * dy;
        z[i] = z[i - 1] + 0.5 * (slope + next_slope) * dy;
        slope = next_slope;
        previous = depth;
    }

    // Choose the initial slope so that the last z is also zero.
    let end = z[n - 1];
    points
        .iter()
        .enumerate()
        .map(|(i, p)| p.extend(z[i] - end * i as f32 / (n - 1) as f32))
        .collect()
}

/// Resample to a uniform step in `y`. Points that go down are ignored.
fn resample(stroke: &[Vec2], count: usize) -> Vec<Vec2> {
    let mut rising: Vec<Vec2> = Vec::with_capacity(stroke.len());
    for &p in stroke {
        if rising.last().is_none_or(|q| p.y > q.y + 1e-6) {
            rising.push(p);
        }
    }
    if rising.len() < 2 {
        let start = rising.first().copied().unwrap_or(Vec2::ZERO);
        return vec![start; count];
    }
    let (bottom, top) = (rising[0].y, rising[rising.len() - 1].y);
    (0..count)
        .map(|i| {
            let y = bottom + (top - bottom) * i as f32 / (count - 1) as f32;
            let k = rising
                .partition_point(|p| p.y < y)
                .clamp(1, rising.len() - 1);
            let (a, b) = (rising[k - 1], rising[k]);
            Vec2::new(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y), y)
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
        for p in reconstruct(&stroke, 32) {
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
        let curve = reconstruct(&stroke, 200);
        assert!(curve[0].z.abs() < 1e-4);
        assert!(curve[199].z.abs() < 1e-3);
        // Paper figure 12: the depth has the same amplitude as the stroke.
        let (low, high) = curve
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.z), h.max(p.z)));
        assert!((1.6..2.6).contains(&(high - low)), "range {}", high - low);
    }

    #[test]
    fn degenerate_strokes_do_not_panic() {
        for stroke in [vec![], vec![Vec2::ZERO], vec![Vec2::Y, Vec2::ZERO]] {
            assert!(reconstruct(&stroke, 8).iter().all(|p| p.is_finite()));
        }
    }
}
