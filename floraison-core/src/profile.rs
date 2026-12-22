//! Profile curve of a surface of revolution, with the polar mapping that the
//! floral diagram uses (paper section 4.1, figure 6).

use crate::Vec2;

/// Outline from the apex on the axis (first) down to the base rim (last).
#[derive(Debug, Clone)]
pub struct Profile {
    points: Vec<Vec2>,
    /// Cumulative arc length at each point.
    arc: Vec<f32>,
    /// Cumulative surface area of revolution at each point.
    area: Vec<f32>,
}

impl Profile {
    /// `points` are `(radius, height)`, ordered from the apex to the base.
    pub fn new(points: Vec<Vec2>) -> Self {
        assert!(points.len() >= 2, "a profile needs at least 2 points");
        let (mut arc, mut area) = (vec![0.0], vec![0.0]);
        for pair in points.windows(2) {
            let ds = pair[0].distance(pair[1]);
            arc.push(arc[arc.len() - 1] + ds);
            let ring = std::f32::consts::PI * (pair[0].x + pair[1].x) * ds;
            area.push(area[area.len() - 1] + ring);
        }
        Self { points, arc, area }
    }

    pub fn points(&self) -> &[Vec2] {
        &self.points
    }

    /// Point at diagram radius `r`: 0 = apex, 1 = base rim, by arc length.
    pub fn at(&self, r: f32) -> Vec2 {
        let (i, k) = locate(&self.arc, r.clamp(0.0, 1.0) * self.arc[self.arc.len() - 1]);
        self.points[i].lerp(self.points[i + 1], k)
    }

    /// Surface area between the apex and diagram radius `r`.
    pub fn area_at(&self, r: f32) -> f32 {
        let (i, k) = locate(&self.arc, r.clamp(0.0, 1.0) * self.arc[self.arc.len() - 1]);
        // The ring area grows with the square of the position on a cone.
        let (a, b) = (self.points[i], self.points[i + 1]);
        let ds = a.distance(b) * k;
        self.area[i] + std::f32::consts::PI * (2.0 * a.x + (b.x - a.x) * k) * ds
    }

    /// Diagram radius that encloses `area`. Inverse of [`Profile::area_at`].
    pub fn radius_of_area(&self, area: f32) -> f32 {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..20 {
            let mid = 0.5 * (low + high);
            if self.area_at(mid) < area {
                low = mid;
            } else {
                high = mid;
            }
        }
        0.5 * (low + high)
    }
}

/// Segment index and fraction of `value` in a sorted cumulative table.
fn locate(table: &[f32], value: f32) -> (usize, f32) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn disc_mapping_is_polar() {
        let disc = Profile::new(vec![Vec2::ZERO, Vec2::new(2.0, 0.0)]);
        assert!((disc.at(0.25).x - 0.5).abs() < 1e-5);
        assert!((disc.area_at(1.0) - 4.0 * PI).abs() < 1e-4);
        assert!((disc.area_at(0.5) - PI).abs() < 1e-4);
        // Equal area on a disc is Vogel's square root.
        let half = disc.radius_of_area(2.0 * PI);
        assert!((half - 0.5f32.sqrt()).abs() < 1e-3);
    }

    #[test]
    fn ends_match_apex_and_base() {
        let p = Profile::new(vec![
            Vec2::new(0.0, 1.0),
            Vec2::new(0.5, 0.8),
            Vec2::new(0.3, 0.0),
        ]);
        assert_eq!(p.at(0.0), Vec2::new(0.0, 1.0));
        assert_eq!(p.at(1.0), Vec2::new(0.3, 0.0));
    }
}
