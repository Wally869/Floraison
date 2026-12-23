//! One continuous skin around branching limbs.
//!
//! Separate tubes show a hard edge where a branch enters the trunk. Here each
//! limb is a distance field. A smooth minimum joins the fields, so a branch
//! leaves the trunk with a collar, as on a real tree. Surface nets then make
//! one mesh of the result. Only the grid points near the wood are stored.

use crate::{Mesh, Surface, Vec2, Vec3};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// A chain of points with a radius at each one.
#[derive(Debug, Clone)]
pub struct Limb {
    pub points: Vec<Vec3>,
    pub radii: Vec<f32>,
    /// Width of the transition to the limbs before this one.
    pub blend: f32,
}

/// Fast hash for grid keys. The default hash is many times slower.
#[derive(Default)]
struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_u64(u64::from(*b));
        }
    }
    fn write_u64(&mut self, n: u64) {
        let h = (self.0 ^ n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
}

type Grid<T> = HashMap<u64, T, BuildHasherDefault<KeyHasher>>;

const BITS: u32 = 21;
const HALF: i32 = 1 << (BITS - 1);
const STEP: [u64; 3] = [1, 1 << BITS, 1 << (2 * BITS)];

fn key(c: [i32; 3]) -> u64 {
    (0..3)
        .map(|a| ((c[a] + HALF).clamp(0, 2 * HALF - 1) as u64) << (BITS * a as u32))
        .sum()
}

fn corner(key: u64) -> [i32; 3] {
    std::array::from_fn(|a| ((key >> (BITS * a as u32)) & ((1 << BITS) - 1)) as i32 - HALF)
}

fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k.max(1e-6);
    a.min(b) - 0.25 * h * h * k
}

/// Build the skin. `cell` is the grid size. `relief` moves the surface inward,
/// `color` gives the vertex color.
pub fn skin(
    limbs: &[Limb],
    cell: f32,
    relief: impl Fn(Vec3) -> f32,
    color: impl Fn(Vec3) -> Vec3,
) -> Mesh {
    let mut field: Grid<f32> = Grid::default();
    let mut own: Grid<f32> = Grid::default();
    for limb in limbs {
        own.clear();
        rasterize(limb, cell, limb.blend + 2.5 * cell, &mut own);
        for (&k, &d) in &own {
            field
                .entry(k)
                .and_modify(|f| *f = smooth_min(*f, d, limb.blend))
                .or_insert(d);
        }
    }
    let position = |k: u64| Vec3::from_array(corner(k).map(|c| c as f32)) * cell;
    for (&k, d) in &mut field {
        if d.abs() < 2.0 * cell {
            *d += relief(position(k));
        }
    }

    // One vertex in each cell that the surface crosses.
    let mut mesh = Mesh::default();
    let mut vertices: Grid<u32> = Grid::default();
    let offsets: [u64; 8] = std::array::from_fn(|i| {
        (0..3)
            .map(|a| if i >> a & 1 == 1 { STEP[a] } else { 0 })
            .sum()
    });
    // No surface point is farther than this from a corner of its cell.
    let near = 2.5 * cell;
    for (&k, first) in &field {
        if first.abs() > near {
            continue;
        }
        let mut d = [0.0f32; 8];
        let mut known = true;
        for (d, o) in d.iter_mut().zip(offsets) {
            match field.get(&(k + o)) {
                Some(v) => *d = *v,
                None => {
                    known = false;
                    break;
                }
            }
        }
        if !known || d.iter().all(|d| *d < 0.0) || d.iter().all(|d| *d >= 0.0) {
            continue;
        }
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        for i in 0..8usize {
            for a in 0..3 {
                let j = i | 1 << a;
                if j != i && (d[i] < 0.0) != (d[j] < 0.0) {
                    let at =
                        |i: usize| Vec3::from_array(std::array::from_fn(|a| (i >> a & 1) as f32));
                    sum += at(i).lerp(at(j), d[i] / (d[i] - d[j]));
                    count += 1.0;
                }
            }
        }
        let p = position(k) + sum / count * cell;
        vertices.insert(k, mesh.positions.len() as u32);
        mesh.positions.push(p);
        mesh.colors.push(color(p));
        mesh.uvs.push(Vec2::new(p.x, p.y));
        mesh.surfaces.push(Surface::Bark);
    }

    // One quad around each grid edge that the surface crosses.
    mesh.normals = vec![Vec3::ZERO; mesh.positions.len()];
    for (&k, &d) in &field {
        if d.abs() > near {
            continue;
        }
        for a in 0..3 {
            let Some(&other) = field.get(&(k + STEP[a])) else {
                continue;
            };
            if (d < 0.0) == (other < 0.0) {
                continue;
            }
            let (u, v) = (STEP[(a + 1) % 3], STEP[(a + 2) % 3]);
            let cells = [k, k - u, k - u - v, k - v].map(|c| vertices.get(&c).copied());
            let [Some(p), Some(q), Some(r), Some(s)] = cells else {
                continue;
            };
            let quad = if d < 0.0 { [p, q, r, s] } else { [p, s, r, q] };
            for t in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let [x, y, z] = t.map(|i| mesh.positions[i as usize]);
                let normal = (y - x).cross(z - x);
                for i in t {
                    mesh.normals[i as usize] += normal;
                }
                mesh.indices.extend(t);
            }
        }
    }
    for n in &mut mesh.normals {
        *n = n.normalize_or(Vec3::Y);
    }
    mesh
}

/// Distance to `limb` at all grid points within `margin` of it.
fn rasterize(limb: &Limb, cell: f32, margin: f32, out: &mut Grid<f32>) {
    for (p, r) in limb.points.windows(2).zip(limb.radii.windows(2)) {
        let reach = Vec3::splat(r[0].max(r[1]) + margin);
        let low = ((p[0].min(p[1]) - reach) / cell).ceil().to_array();
        let high = ((p[0].max(p[1]) + reach) / cell).floor().to_array();
        let [low, high] = [low, high].map(|v| v.map(|c| c as i32));
        let axis = p[1] - p[0];
        let scale = 1.0 / axis.length_squared().max(1e-12);
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                let column = Vec3::new(x as f32, y as f32, 0.0) * cell;
                let Some((from, to)) = reach_along_z(p, column, reach.x) else {
                    continue;
                };
                let from = ((from / cell).ceil() as i32).max(low[2]);
                let to = ((to / cell).floor() as i32).min(high[2]);
                for z in from..=to {
                    let q = Vec3::new(x as f32, y as f32, z as f32) * cell;
                    let t = ((q - p[0]).dot(axis) * scale).clamp(0.0, 1.0);
                    let d = q.distance(p[0] + axis * t) - (r[0] + (r[1] - r[0]) * t);
                    if d <= margin {
                        out.entry(key([x, y, z]))
                            .and_modify(|v| *v = v.min(d))
                            .or_insert(d);
                    }
                }
            }
        }
    }
}

/// Range of z in which the line through `column` can be within `reach` of the
/// segment. The range can be too large, but never too small.
fn reach_along_z(p: &[Vec3], column: Vec3, reach: f32) -> Option<(f32, f32)> {
    let (a, b) = (p[0].truncate(), p[1].truncate());
    let q = column.truncate();
    let axis = b - a;
    let length = axis.length();
    if length < 1e-6 {
        let half = (reach * reach - q.distance_squared(a)).max(0.0).sqrt();
        return (q.distance(a) <= reach)
            .then(|| (p[0].z.min(p[1].z) - half, p[0].z.max(p[1].z) + half));
    }
    let along = (q - a).dot(axis) / length;
    let side = (q - a).perp_dot(axis) / length;
    if side.abs() > reach {
        return None;
    }
    // Part of the segment that is near enough, seen along z.
    let half = (reach * reach - side * side).sqrt();
    let (from, to) = ((along - half).max(0.0), (along + half).min(length));
    if from > to {
        return None;
    }
    let z = |t: f32| p[0].z + (p[1].z - p[0].z) * t / length;
    let (z0, z1) = (z(from), z(to));
    Some((z0.min(z1) - half, z0.max(z1) + half))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fork() -> Mesh {
        let limb = |points: Vec<Vec3>, radius: f32, blend| Limb {
            radii: vec![radius; points.len()],
            points,
            blend,
        };
        let limbs = [
            limb(vec![Vec3::ZERO, Vec3::Y * 4.0], 0.5, 0.1),
            limb(vec![Vec3::Y * 2.0, Vec3::new(3.0, 3.0, 0.0)], 0.3, 0.4),
        ];
        skin(&limbs, 0.1, |_| 0.0, |_| Vec3::ONE)
    }

    #[test]
    fn limbs_become_one_closed_surface() {
        let mesh = fork();
        assert!(mesh.triangle_count() > 500);
        // Closed: each directed edge has its opposite.
        let mut edges = std::collections::HashSet::new();
        for t in mesh.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                assert!(edges.insert((a, b)));
            }
        }
        assert!(edges.iter().all(|(a, b)| edges.contains(&(*b, *a))));
        // One piece: a walk from vertex 0 gets everywhere.
        let mut next = vec![Vec::new(); mesh.vertex_count()];
        for (a, b) in &edges {
            next[*a as usize].push(*b as usize);
        }
        let mut seen = vec![false; next.len()];
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            if !std::mem::replace(&mut seen[i], true) {
                stack.extend(&next[i]);
            }
        }
        assert!(seen.iter().all(|s| *s));
    }

    #[test]
    fn surface_is_at_the_radius_and_faces_outward() {
        let mesh = fork();
        for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
            // The trunk below the fork.
            if (0.3..1.0).contains(&p.y) {
                let radial = Vec3::new(p.x, 0.0, p.z);
                assert!((radial.length() - 0.5).abs() < 0.03);
                assert!(n.dot(radial.normalize()) > 0.95);
            }
        }
    }
}
