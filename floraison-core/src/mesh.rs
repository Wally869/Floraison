//! Triangle mesh and the one parametric surface builder that all organs use.

use crate::{Frame, Mat4, Vec2, Vec3};

/// What a surface is made of. The renderer uses it to select the material.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Surface {
    /// Smooth and moist: filament, pistil, receptacle.
    #[default]
    Smooth = 0,
    Petal = 1,
    Leaf = 2,
    Stem = 3,
    Bark = 4,
    /// Anthers, covered with grains.
    Pollen = 5,
}

impl Surface {
    /// Leaves, sepals and bracts use the petal model. Green ones are leaves.
    pub fn of_blade(color: Vec3) -> Self {
        if color.y > color.x && color.y > color.z {
            Surface::Leaf
        } else {
            Surface::Petal
        }
    }
}

/// Indexed triangle mesh with per-vertex normal, UV and sRGB color.
///
/// Surfaces are single-sided sheets. Render them double-sided.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub colors: Vec<Vec3>,
    pub surfaces: Vec<Surface>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Reserve space for `n` more copies of `other`.
    pub fn reserve_copies(&mut self, other: &Mesh, n: usize) {
        self.positions.reserve(other.positions.len() * n);
        self.normals.reserve(other.normals.len() * n);
        self.uvs.reserve(other.uvs.len() * n);
        self.colors.reserve(other.colors.len() * n);
        self.surfaces.reserve(other.surfaces.len() * n);
        self.indices.reserve(other.indices.len() * n);
    }

    /// Set the material of the complete mesh.
    pub fn made_of(mut self, surface: Surface) -> Self {
        self.surfaces.fill(surface);
        self
    }

    /// Change the color of each vertex. `f` gets the UV and the color.
    pub fn shaded(mut self, f: impl Fn(Vec2, Vec3) -> Vec3) -> Self {
        for (color, uv) in self.colors.iter_mut().zip(&self.uvs) {
            *color = f(*uv, *color).clamp(Vec3::ZERO, Vec3::ONE);
        }
        self
    }

    /// Append `other` unchanged.
    pub fn append(&mut self, other: &Mesh) {
        let offset = self.positions.len() as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.uvs.extend_from_slice(&other.uvs);
        self.colors.extend_from_slice(&other.colors);
        self.surfaces.extend_from_slice(&other.surfaces);
        self.indices
            .extend(other.indices.iter().map(|i| i + offset));
    }

    /// Append `other` with a transform, without an intermediate copy.
    pub fn append_transformed(&mut self, other: &Mesh, matrix: &Mat4) {
        let offset = self.positions.len() as u32;
        let normal_matrix = matrix.inverse().transpose();
        self.positions
            .extend(other.positions.iter().map(|p| matrix.transform_point3(*p)));
        self.normals.extend(
            other
                .normals
                .iter()
                .map(|n| normal_matrix.transform_vector3(*n).normalize_or(Vec3::Y)),
        );
        self.uvs.extend_from_slice(&other.uvs);
        self.colors.extend_from_slice(&other.colors);
        self.surfaces.extend_from_slice(&other.surfaces);
        self.indices
            .extend(other.indices.iter().map(|i| i + offset));
    }

    /// Build a surface from a `(cols + 1) x (rows + 1)` grid of points.
    ///
    /// `point(col, row)` returns the position and color of a grid vertex.
    /// The normal is `dP/dcol x dP/drow`. With `closed`, the first and last
    /// columns are the same line on the surface (a tube) and share normals.
    pub fn from_grid(
        cols: usize,
        rows: usize,
        closed: bool,
        mut point: impl FnMut(usize, usize) -> (Vec3, Vec3),
    ) -> Self {
        let stride = cols + 1;
        let count = stride * (rows + 1);
        let mut mesh = Mesh {
            positions: Vec::with_capacity(count),
            normals: Vec::with_capacity(count),
            uvs: Vec::with_capacity(count),
            colors: Vec::with_capacity(count),
            surfaces: vec![Surface::default(); count],
            indices: Vec::with_capacity(cols * rows * 6),
        };

        for row in 0..=rows {
            for col in 0..=cols {
                let (position, color) = point(col, row);
                mesh.positions.push(position);
                mesh.colors.push(color);
                mesh.uvs.push(Vec2::new(
                    col as f32 / cols as f32,
                    row as f32 / rows as f32,
                ));
            }
        }
        mesh.compute_grid_normals(cols, rows, closed);

        for row in 0..rows {
            for col in 0..cols {
                let i = row * stride + col;
                let (a, b, c, d) = (i, i + 1, i + 1 + stride, i + stride);
                for [x, y, z] in [[a, b, c], [a, c, d]] {
                    let (p, q, r) = (mesh.positions[x], mesh.positions[y], mesh.positions[z]);
                    // Poles and pointed tips collapse one edge of the quad.
                    if (q - p).cross(r - p).length_squared() > 1e-16 {
                        mesh.indices.extend([x as u32, y as u32, z as u32]);
                    }
                }
            }
        }
        mesh
    }

    /// Central-difference normals. A row collapsed to one point has no column
    /// tangent, so its normal comes from the triangles next to it.
    fn compute_grid_normals(&mut self, cols: usize, rows: usize, closed: bool) {
        let stride = cols + 1;
        let p = &self.positions;
        let mut normals = vec![Vec3::ZERO; p.len()];
        for row in 0..=rows {
            for col in 0..=cols {
                let (left, right) = if closed && (col == 0 || col == cols) {
                    (cols - 1, 1)
                } else {
                    (col.saturating_sub(1), (col + 1).min(cols))
                };
                let (below, above) = (row.saturating_sub(1), (row + 1).min(rows));
                let du = p[row * stride + right] - p[row * stride + left];
                let dv = p[above * stride + col] - p[below * stride + col];
                // Rounding noise on a collapsed row is not a tangent.
                if du.length_squared() > 1e-8 * dv.length_squared() {
                    normals[row * stride + col] = du.cross(dv).normalize_or_zero();
                }
            }
        }
        for (row, neighbor) in [(0, 1.min(rows)), (rows, rows.saturating_sub(1))] {
            let line = row * stride..(row + 1) * stride;
            if normals[line.clone()].contains(&Vec3::ZERO) {
                // Area-weighted mean of the triangles that meet at the point.
                let sign = if row == 0 { 1.0 } else { -1.0 };
                let mean: Vec3 = (0..cols)
                    .map(|col| {
                        let (a, b) = (neighbor * stride + col, neighbor * stride + col + 1);
                        (p[b] - p[a]).cross((p[a] - p[row * stride]) * sign)
                    })
                    .sum();
                let mean = mean.normalize_or(Vec3::Y);
                for n in &mut normals[line] {
                    if *n == Vec3::ZERO {
                        *n = mean;
                    }
                }
            }
        }
        for n in &mut normals {
            *n = n.normalize_or(Vec3::Y);
        }
        self.normals = normals;
    }

    /// Sweep a circle along `frames`. This makes stems, filaments and styles.
    ///
    /// `radius(t)` gives the radius at `t` in `[0, 1]`.
    pub fn tube(
        frames: &[Frame],
        segments: usize,
        color: Vec3,
        radius: impl Fn(f32) -> f32,
    ) -> Self {
        assert!(frames.len() >= 2, "a tube needs at least 2 frames");
        let rows = frames.len() - 1;
        let segments = segments.max(3);
        let ring = unit_ring(segments);
        Self::from_grid(segments, rows, true, |col, row| {
            let offset = ring[col] * radius(row as f32 / rows as f32);
            (frames[row].point(Vec3::new(offset.x, 0.0, offset.y)), color)
        })
    }

    /// Revolve `(radius, height)` points, ordered bottom to top, around Y.
    pub fn revolve(points: &[Vec2], segments: usize, color: Vec3) -> Self {
        assert!(points.len() >= 2, "a revolution needs at least 2 points");
        let segments = segments.max(3);
        let ring = unit_ring(segments);
        Self::from_grid(segments, points.len() - 1, true, |col, row| {
            let (p, d) = (points[row], ring[col]);
            (Vec3::new(p.x * d.x, p.y, p.x * d.y), color)
        })
    }

    /// Axis-aligned ellipsoid centered on the origin.
    pub fn ellipsoid(radii: Vec3, segments: usize, color: Vec3) -> Self {
        Self::pod(radii, segments, color, |_, _| 1.0)
    }

    /// Ellipsoid with furrows or ribs. `girth(angle, t)` scales its radius at
    /// an angle around +Y, where `t` is 0 at the bottom and 1 at the top.
    pub fn pod(radii: Vec3, segments: usize, color: Vec3, girth: impl Fn(f32, f32) -> f32) -> Self {
        let segments = segments.max(4);
        let rows = (segments / 2).max(3);
        let ring = unit_ring(segments);
        Self::from_grid(segments, rows, true, |col, row| {
            // Exact zero at the poles, so that the pole triangles collapse.
            let (sin, cos) = match row {
                0 => (0.0, 1.0),
                r if r == rows => (0.0, -1.0),
                r => (r as f32 / rows as f32 * std::f32::consts::PI).sin_cos(),
            };
            let d = ring[col];
            let wide = sin * girth(d.y.atan2(d.x), row as f32 / rows as f32);
            (Vec3::new(wide * d.x, -cos, wide * d.y) * radii, color)
        })
    }
}

/// `segments + 1` points on the unit circle. The last point equals the first.
/// Clockwise in XZ, so that surfaces of revolution have outward normals.
pub fn unit_ring(segments: usize) -> Vec<Vec2> {
    (0..=segments)
        .map(|i| {
            let angle = -((i % segments) as f32) / segments as f32 * std::f32::consts::TAU;
            Vec2::new(angle.cos(), angle.sin())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bent_spine, Bend, Quat};

    fn assert_valid(mesh: &Mesh) {
        let n = mesh.vertex_count();
        assert!(n > 0);
        assert_eq!(mesh.normals.len(), n);
        assert_eq!(mesh.uvs.len(), n);
        assert_eq!(mesh.colors.len(), n);
        assert_eq!(mesh.surfaces.len(), n);
        assert!(mesh.indices.iter().all(|&i| (i as usize) < n));
        assert!(mesh.positions.iter().all(|p| p.is_finite()));
        assert!(mesh.normals.iter().all(|n| (n.length() - 1.0).abs() < 1e-3));
    }

    /// Winding and stored normals must both point away from the center.
    fn assert_outward(mesh: &Mesh, center: Vec3) {
        for t in mesh.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize]);
            let out = (a + b + c) / 3.0 - center;
            assert!((b - a).cross(c - a).dot(out) > 0.0, "inward triangle");
        }
        for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
            assert!(n.dot(*p - center) > 0.0, "inward normal at {p}");
        }
    }

    #[test]
    fn ellipsoid_faces_outward() {
        let mesh = Mesh::ellipsoid(Vec3::new(1.0, 2.0, 0.5), 12, Vec3::ONE);
        assert_valid(&mesh);
        assert_outward(&mesh, Vec3::ZERO);
    }

    #[test]
    fn closed_revolution_faces_outward() {
        let points = [
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.5),
            Vec2::new(0.0, 1.0),
        ];
        let mesh = Mesh::revolve(&points, 10, Vec3::ONE);
        assert_valid(&mesh);
        assert_outward(&mesh, Vec3::new(0.0, 0.5, 0.0));
    }

    #[test]
    fn tube_normals_are_radial() {
        let frames = bent_spine(2.0, &Bend::default(), 4);
        let mesh = Mesh::tube(&frames, 8, Vec3::ONE, |_| 0.1);
        assert_valid(&mesh);
        for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
            let radial = Vec3::new(p.x, 0.0, p.z).normalize();
            assert!(n.dot(radial) > 0.99);
        }
    }

    #[test]
    fn append_transformed_offsets_indices() {
        let part = Mesh::ellipsoid(Vec3::ONE, 6, Vec3::ONE);
        let mut mesh = part.clone();
        let matrix = Mat4::from_scale_rotation_translation(
            Vec3::splat(2.0),
            Quat::from_rotation_z(0.5),
            Vec3::X * 5.0,
        );
        mesh.append_transformed(&part, &matrix);
        assert_eq!(mesh.vertex_count(), 2 * part.vertex_count());
        assert_eq!(mesh.triangle_count(), 2 * part.triangle_count());
        assert_valid(&mesh);
        let moved = mesh.positions[part.vertex_count()];
        assert!((moved - matrix.transform_point3(part.positions[0])).length() < 1e-5);
    }
}
