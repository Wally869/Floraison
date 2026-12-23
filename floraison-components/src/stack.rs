//! Overlap of petals.
//!
//! Real petals develop in a stack, so they touch but never cross. Petals that
//! are placed independently do cross. [`Stack`] adds them from the inside out
//! and lays each one over the petals below it.
//!
//! Seen from the flower center, a petal is close to a height field: for each
//! azimuth and distance there is one angle from the flower axis. The stack
//! keeps the largest angle so far. A vertex below that value turns outward
//! around the center, which keeps its distance and thus the petal length.

use floraison_core::{lerp, smoothstep, Mesh, Vec3};
use std::f32::consts::{PI, TAU};

const AZIMUTHS: usize = 144;
const DISTANCES: usize = 40;
/// Space between two petals as a fraction of the flower radius.
const GAP: f32 = 0.02;
/// Azimuth cells on each side that a vertex must clear, about half a triangle.
const CLEARANCE: i32 = 4;
/// Largest correction, in radians.
const MAX_TURN: f32 = 1.3;

/// A petal in flower space, as a vertex grid.
pub struct Sheet {
    pub points: Vec<Vec3>,
    pub colors: Vec<Vec3>,
    pub cols: usize,
    pub rows: usize,
}

impl Sheet {
    pub fn mesh(&self) -> Mesh {
        let stride = self.cols + 1;
        Mesh::from_grid(self.cols, self.rows, false, |c, r| {
            let i = r * stride + c;
            (self.points[i], self.colors[i])
        })
    }
}

/// Azimuth, distance and angle from the axis (+Y).
pub(crate) fn polar(d: Vec3) -> (f32, f32, f32) {
    let distance = d.length();
    let angle = (d.y / distance.max(1e-6)).clamp(-1.0, 1.0).acos();
    (d.z.atan2(d.x), distance, angle)
}

/// Largest angle from the axis by azimuth and distance.
pub struct Stack {
    center: Vec3,
    reach: f32,
    angles: Vec<f32>,
}

impl Stack {
    /// `reach` is the distance from `center` to the farthest petal vertex.
    pub fn new(center: Vec3, reach: f32) -> Self {
        Self {
            center,
            reach: reach.max(1e-3),
            angles: vec![f32::NEG_INFINITY; AZIMUTHS * DISTANCES],
        }
    }

    fn polar(&self, p: Vec3) -> (f32, f32, f32) {
        polar(p - self.center)
    }

    fn position(&self, azimuth: f32, distance: f32, angle: f32) -> Vec3 {
        let (sin, cos) = angle.sin_cos();
        let r = distance * sin;
        self.center + Vec3::new(r * azimuth.cos(), distance * cos, r * azimuth.sin())
    }

    fn cell(&self, azimuth: f32, distance: f32) -> (f32, f32) {
        (
            azimuth.rem_euclid(TAU) / TAU * AZIMUTHS as f32,
            distance / self.reach * (DISTANCES - 1) as f32,
        )
    }

    /// Largest angle in the cells around a position.
    fn lookup(&self, azimuth: f32, distance: f32) -> f32 {
        let (a, d) = self.cell(azimuth, distance);
        let mut angle = f32::NEG_INFINITY;
        for row in [d.floor(), d.ceil()] {
            let row = (row as usize).min(DISTANCES - 1);
            for col in a.floor() as i32 - CLEARANCE..=a.ceil() as i32 + CLEARANCE {
                let col = col.rem_euclid(AZIMUTHS as i32) as usize;
                angle = angle.max(self.angles[row * AZIMUTHS + col]);
            }
        }
        angle
    }

    /// Move `sheet` outside of the stack, then add it.
    pub fn add(&mut self, sheet: &mut Sheet) {
        let stride = sheet.cols + 1;
        let gap = GAP * self.reach;
        let polar: Vec<_> = sheet.points.iter().map(|p| self.polar(*p)).collect();

        let wanted: Vec<f32> = polar
            .iter()
            .map(|&(a, d, angle)| {
                // Near the center all petals meet. That part is hidden.
                let free = smoothstep(d / self.reach * 9.0 - 0.6);
                let limit = self.lookup(a, d) + gap / d.max(gap);
                ((limit - angle) * free).clamp(0.0, MAX_TURN)
            })
            .collect();

        if wanted.iter().any(|w| *w > 0.0) {
            let turn = spread(&wanted, stride);
            for (point, (&(a, d, angle), t)) in sheet.points.iter_mut().zip(polar.iter().zip(turn))
            {
                if t > 0.0 {
                    *point = self.position(a, d, (angle + t).min(0.97 * PI));
                }
            }
        }
        self.rasterize(sheet);
    }

    fn rasterize(&mut self, sheet: &Sheet) {
        let stride = sheet.cols + 1;
        for row in 0..sheet.rows {
            for col in 0..sheet.cols {
                let i = row * stride + col;
                let quad = [i, i + 1, i + stride, i + stride + 1].map(|k| sheet.points[k]);
                let size = quad[0].distance(quad[3]).max(quad[1].distance(quad[2]));
                let far = quad[0].distance(self.center).max(1e-3);
                let cells =
                    (size / far * AZIMUTHS as f32 / TAU).max(size / self.reach * DISTANCES as f32);
                let n = (cells.ceil() as usize).clamp(1, 12);
                for v in 0..=n {
                    let v = v as f32 / n as f32;
                    let (a, b) = (quad[0].lerp(quad[2], v), quad[1].lerp(quad[3], v));
                    for u in 0..=n {
                        let (azimuth, d, angle) = self.polar(a.lerp(b, u as f32 / n as f32));
                        let (col, row) = self.cell(azimuth, d);
                        let row = (row.round() as usize).min(DISTANCES - 1);
                        let cell =
                            &mut self.angles[row * AZIMUTHS + col.round() as usize % AZIMUTHS];
                        *cell = cell.max(angle);
                    }
                }
            }
        }
    }
}

/// Let the neighbors of a moved vertex follow it, so that no step appears.
fn spread(wanted: &[f32], stride: usize) -> Vec<f32> {
    let rows = wanted.len() / stride;
    let mut turn = wanted.to_vec();
    for _ in 0..6 {
        let old = turn.clone();
        for row in 0..rows {
            for col in 0..stride {
                let i = row * stride + col;
                let mean = 0.25
                    * (old[row * stride + col.saturating_sub(1)]
                        + old[row * stride + (col + 1).min(stride - 1)]
                        + old[row.saturating_sub(1) * stride + col]
                        + old[(row + 1).min(rows - 1) * stride + col]);
                // The attachment does not move.
                let free = smoothstep(row as f32 / (rows - 1).max(1) as f32 * 4.0);
                turn[i] = wanted[i].max(lerp(old[i], mean, 0.8) * free);
            }
        }
    }
    turn
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upright petal at `x`, 1 wide and 2 high.
    fn sheet(x: f32) -> Sheet {
        let (cols, rows) = (6, 10);
        let mut points = Vec::new();
        for r in 0..=rows {
            for c in 0..=cols {
                points.push(Vec3::new(
                    x,
                    2.0 * r as f32 / rows as f32,
                    c as f32 / cols as f32 - 0.5,
                ));
            }
        }
        Sheet {
            colors: vec![Vec3::ONE; points.len()],
            points,
            cols,
            rows,
        }
    }

    #[test]
    fn an_outer_petal_moves_over_an_inner_one() {
        let mut stack = Stack::new(Vec3::ZERO, 2.5);
        let mut inner = sheet(0.8);
        stack.add(&mut inner);
        // This one starts inside.
        let mut outer = sheet(0.3);
        let tip = outer.points.len() - 4;
        let before = outer.points[tip];
        stack.add(&mut outer);
        let after = outer.points[tip];
        assert!(after.x > 0.8, "{after}");
        assert!((after.length() - before.length()).abs() < 1e-4);
    }

    #[test]
    fn separate_petals_do_not_move() {
        let mut stack = Stack::new(Vec3::ZERO, 2.5);
        stack.add(&mut sheet(0.8));
        let mut opposite = sheet(-0.8);
        let before = opposite.points.clone();
        stack.add(&mut opposite);
        assert_eq!(before, opposite.points);
    }
}
