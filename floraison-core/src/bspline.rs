//! Clamped uniform cubic B-spline surfaces (paper section 5.1).

use crate::Vec3;

/// Four non-zero cubic basis weights at one parameter value.
#[derive(Debug, Clone, Copy)]
struct Weights {
    first: usize,
    w: [f32; 4],
}

/// Knot `i` of the clamped uniform cubic knot vector for `n` control points.
fn knot(i: usize, n: usize) -> f32 {
    (i.clamp(3, n) - 3) as f32 / (n - 3) as f32
}

/// Basis weights for `t` in `[0, 1]`, by the non-recursive triangular scheme.
fn weights(t: f32, n: usize) -> Weights {
    let span = 3 + ((t * (n - 3) as f32) as usize).min(n - 4);
    let mut w = [1.0, 0.0, 0.0, 0.0];
    let (mut left, mut right) = ([0.0; 4], [0.0; 4]);
    for degree in 1..4 {
        left[degree] = t - knot(span + 1 - degree, n);
        right[degree] = knot(span + degree, n) - t;
        let mut saved = 0.0;
        for r in 0..degree {
            let term = w[r] / (right[r + 1] + left[degree - r]);
            w[r] = saved + right[r + 1] * term;
            saved = left[degree - r] * term;
        }
        w[degree] = saved;
    }
    Weights { first: span - 3, w }
}

/// Bicubic surface over an `nu x nv` control net, stored row by row in `v`.
pub struct Surface {
    pub control: Vec<Vec3>,
    pub nu: usize,
    pub nv: usize,
}

impl Surface {
    /// Evaluate on a regular grid of `(cols + 1) x (rows + 1)` points, row by
    /// row. The basis is computed once per row and once per column.
    pub fn sample(&self, cols: usize, rows: usize) -> Vec<Vec3> {
        assert!(self.nu >= 4 && self.nv >= 4, "cubic needs a 4 x 4 net");
        assert_eq!(self.control.len(), self.nu * self.nv);
        let table = |count: usize, n: usize| -> Vec<Weights> {
            (0..=count)
                .map(|i| weights(i as f32 / count as f32, n))
                .collect()
        };
        let us = table(cols, self.nu);
        let vs = table(rows, self.nv);

        let mut out = Vec::with_capacity((cols + 1) * (rows + 1));
        let mut line = vec![Vec3::ZERO; self.nu];
        for v in &vs {
            for (u, point) in line.iter_mut().enumerate() {
                *point = (0..4)
                    .map(|k| self.control[(v.first + k) * self.nu + u] * v.w[k])
                    .sum();
            }
            out.extend(
                us.iter()
                    .map(|u| (0..4).map(|k| line[u.first + k] * u.w[k]).sum::<Vec3>()),
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_partition_unity() {
        for n in 4..12 {
            for i in 0..=50 {
                let b = weights(i as f32 / 50.0, n);
                assert!((b.w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
                assert!(b.w.iter().all(|w| *w >= -1e-6));
                assert!(b.first + 4 <= n);
            }
        }
    }

    #[test]
    fn surface_interpolates_corners_and_planes() {
        let (nu, nv) = (5, 7);
        let mut control = Vec::new();
        for v in 0..nv {
            for u in 0..nu {
                let (x, y) = (u as f32, v as f32);
                control.push(Vec3::new(x, y, 0.5 * x - 0.25 * y));
            }
        }
        let surface = Surface {
            control: control.clone(),
            nu,
            nv,
        };
        let grid = surface.sample(8, 10);
        assert_eq!(grid.len(), 9 * 11);
        assert!((grid[0] - control[0]).length() < 1e-5);
        assert!((*grid.last().unwrap() - *control.last().unwrap()).length() < 1e-4);
        // Affine invariance: points of a planar net stay on the plane.
        for p in grid {
            assert!((p.z - (0.5 * p.x - 0.25 * p.y)).abs() < 1e-4);
        }
    }
}
