//! Room for stamens and pistils.
//!
//! Each organ is a chain of capsules that can turn around its attachment.
//! Organs that touch turn away from each other. Petals do not move: an organ
//! that goes through a petal turns back to the inside of the flower. If that is
//! not sufficient, it becomes shorter.

use floraison_core::{Frame, Mat4, Mesh, Quat, Vec3};
use std::f32::consts::TAU;

const STEPS: usize = 24;
/// Dense discs are already packed. They need only a few steps.
const DENSE: usize = 300;
/// Largest total turn, in radians.
const MAX_TURN: f32 = 1.1;
/// Smallest size after an organ is made shorter to stay behind the petals.
const MIN_SIZE: f32 = 0.45;

/// Smallest width after an organ in a dense disc becomes thinner.
const MIN_WIDTH: f32 = 0.55;
/// The list of near pairs is made again after this number of steps.
const REFRESH: usize = 6;

/// Segment with a radius.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Capsule {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
}

impl Capsule {
    /// Capsules along a tube. Straight parts need few of them.
    pub fn chain(spine: &[Frame], radius: impl Fn(f32) -> f32) -> Vec<Capsule> {
        let last = spine.len() - 1;
        let count = last.div_ceil(3).max(1);
        let at = |i: usize| i * last / count;
        (0..count)
            .map(|i| Capsule {
                a: spine[at(i)].position,
                b: spine[at(i + 1)].position,
                radius: radius((i as f32 + 0.5) / count as f32),
            })
            .collect()
    }

    /// Capsule inside of an ellipsoid with its long axis along `axis`.
    pub fn ellipsoid(center: Vec3, axis: Vec3, length: f32, width: f32) -> Capsule {
        let half = axis * (0.5 * (length - width).max(0.0));
        Capsule {
            a: center - half,
            b: center + half,
            radius: 0.5 * width,
        }
    }
}

pub(crate) struct Organ {
    /// From organ space to flower space.
    pub matrix: Mat4,
    /// In flower space, relative to the attachment.
    parts: Vec<Capsule>,
    /// How easily other organs push it. The pistil is stiff.
    mobility: f32,
    /// It grows inside of all petals, whatever its direction.
    inside: bool,
    turn: Quat,
    size: f32,
    width: f32,
    reach: f32,
}

impl Organ {
    pub fn new(matrix: Mat4, parts: &[Capsule], mobility: f32, inside: bool) -> Self {
        let scale = matrix.y_axis.truncate().length();
        let parts: Vec<Capsule> = parts
            .iter()
            .map(|c| Capsule {
                a: matrix.transform_vector3(c.a),
                b: matrix.transform_vector3(c.b),
                radius: c.radius * scale,
            })
            .collect();
        Self {
            matrix,
            reach: parts
                .iter()
                .map(|c| c.a.length().max(c.b.length()) + c.radius)
                .fold(0.0, f32::max),
            parts,
            mobility,
            inside,
            turn: Quat::IDENTITY,
            size: 1.0,
            width: 1.0,
        }
    }

    fn base(&self) -> Vec3 {
        self.matrix.w_axis.truncate()
    }

    fn posed(&self) -> impl Iterator<Item = Capsule> + '_ {
        self.parts.iter().map(|c| Capsule {
            a: self.turn * c.a,
            b: self.turn * c.b,
            radius: c.radius,
        })
    }

    /// Turn so that the point at `arm` from the attachment moves by `push`.
    fn rotation(arm: Vec3, push: Vec3) -> Vec3 {
        arm.cross(push) / arm.length_squared().max(1e-8)
    }

    fn apply(&mut self, rotation: Vec3) {
        let turn = Quat::from_scaled_axis(rotation.clamp_length_max(0.15)) * self.turn;
        let (axis, angle) = turn.normalize().to_axis_angle();
        let angle = if angle > 0.5 * TAU {
            angle - TAU
        } else {
            angle
        };
        self.turn = Quat::from_axis_angle(axis, angle.clamp(-MAX_TURN, MAX_TURN));
    }

    fn finish(&mut self) {
        let base = Mat4::from_translation(self.base());
        let turn = Mat4::from_quat(self.turn) * Mat4::from_scale(Vec3::splat(self.size));
        let thin = Mat4::from_scale(Vec3::new(self.width, 1.0, self.width));
        self.matrix = base * turn * base.inverse() * self.matrix * thin;
    }
}

/// Nearest points of two segments.
fn nearest(p: &Capsule, q: &Capsule) -> (Vec3, Vec3) {
    let (u, v, w) = (p.b - p.a, q.b - q.a, p.a - q.a);
    let (uu, vv, uv) = (u.length_squared(), v.length_squared(), u.dot(v));
    let (uw, vw) = (u.dot(w), v.dot(w));
    let det = uu * vv - uv * uv;
    let mut s = if det > 1e-9 * uu * vv {
        ((uv * vw - vv * uw) / det).clamp(0.0, 1.0)
    } else {
        // Parallel or a point: start at the far end, where the lever is long.
        1.0
    };
    let t = ((uv * s + vw) / vv.max(1e-12)).clamp(0.0, 1.0);
    if uu > 1e-12 {
        s = ((uv * t - uw) / uu).clamp(0.0, 1.0);
    }
    (p.a + u * s, q.a + v * t)
}

/// Stamens grow around the pistils, not inside of them.
fn clear_pistils(organs: &mut [Organ]) {
    let pistils: Vec<(Vec3, f32)> = organs
        .iter()
        .filter(|o| o.mobility < 1.0)
        .map(|o| (o.base(), o.parts[0].radius))
        .collect();
    for organ in organs.iter_mut().filter(|o| o.mobility >= 1.0) {
        let radius = organ.parts[0].radius;
        for (base, r) in &pistils {
            let mut apart = organ.base() - *base;
            apart.y = 0.0;
            let missing = 1.1 * (r + radius) - apart.length();
            if missing > 0.0 {
                // The receptacle is lower farther from its center.
                let shift = apart.normalize_or(Vec3::X) - Vec3::Y * 0.3;
                organ.matrix.w_axis += (shift * missing).extend(0.0);
            }
        }
    }
}

/// Separate the organs, and keep them inside of `petals`.
pub(crate) fn separate(organs: &mut [Organ], petals: &Mesh) {
    let count = organs.len();
    if count == 0 {
        return;
    }
    clear_pistils(organs);
    let walls = Walls::new(petals, organs);
    let inside: Vec<bool> = organs
        .iter()
        .map(|o| o.inside || walls.is_inside(o))
        .collect();

    let mut spread = vec![(Vec3::ZERO, 0.0f32); count];
    let mut near = Near::default();
    let steps = if count > DENSE { 4 } else { STEPS };
    for step in 0..steps {
        near.pose(organs);
        if step % REFRESH == 0 {
            near.find_pairs();
        }
        spread.fill((Vec3::ZERO, 0.0));
        near.contacts(|i, j, p, q, radii| {
            let apart = p - q;
            let depth = 1.06 * radii - apart.length();
            if depth <= 0.0 {
                return;
            }
            let (bi, bj) = (organs[i].base(), organs[j].base());
            let side = apart.normalize_or((bi - bj).normalize_or(Vec3::X));
            let (mi, mj) = (organs[i].mobility, organs[j].mobility);
            let push = side * (depth / (mi + mj));
            for (k, arm, push) in [(i, p - bi, push * mi), (j, q - bj, push * -mj)] {
                // At the attachment, contact is natural.
                if arm.length() > 1.2 * radii {
                    spread[k].0 += Organ::rotation(arm, push);
                    spread[k].1 += 1.0;
                }
            }
        });
        for (i, organ) in organs.iter().enumerate() {
            if inside[i] {
                walls.push_back(organ, &mut spread[i]);
            }
        }
        let mut moved = false;
        for (organ, (sum, contacts)) in organs.iter_mut().zip(&spread) {
            if *contacts > 0.0 {
                moved = true;
                // Between the mean and the sum: stable, but not slow.
                organ.apply(*sum / contacts.sqrt());
            }
        }
        if !moved {
            break;
        }
    }

    // In a dense disc there is no more room. Make the organs thinner.
    near.pose(organs);
    near.find_pairs();
    let mut width = vec![1.0f32; count];
    near.contacts(|i, j, p, q, radii| {
        let arm = (p - organs[i].base())
            .length()
            .min((q - organs[j].base()).length());
        if arm > 0.7 * radii {
            let free = (p.distance(q) / radii).max(MIN_WIDTH);
            for k in [i, j] {
                if organs[k].mobility >= 1.0 {
                    width[k] = width[k].min(free);
                }
            }
        }
    });
    for ((organ, inside), width) in organs.iter_mut().zip(inside).zip(width) {
        organ.width = width;
        if inside {
            organ.size = walls.free_size(organ);
        }
        organ.finish();
    }
}

/// Capsules in flower space, and the pairs that can touch soon.
#[derive(Default)]
struct Near {
    /// Capsule and the index of its organ.
    parts: Vec<(Capsule, usize)>,
    pairs: Vec<(u32, u32)>,
}

impl Near {
    fn pose(&mut self, organs: &[Organ]) {
        self.parts.clear();
        for (i, organ) in organs.iter().enumerate() {
            let base = organ.base();
            self.parts.extend(organ.posed().map(|c| {
                let (a, b) = (c.a + base, c.b + base);
                (Capsule { a, b, ..c }, i)
            }));
        }
    }

    /// Sweep along X, so that far organs are not compared.
    fn find_pairs(&mut self) {
        let ball = |c: &Capsule| (0.5 * (c.a + c.b), 0.5 * c.a.distance(c.b) + 2.0 * c.radius);
        let mut order: Vec<(f32, f32, u32)> = self
            .parts
            .iter()
            .enumerate()
            .map(|(k, (c, _))| {
                let (center, r) = ball(c);
                (center.x - r, center.x + r, k as u32)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.pairs.clear();
        for (n, &(_, end, i)) in order.iter().enumerate() {
            let (p, organ) = &self.parts[i as usize];
            let (center, r) = ball(p);
            for &(start, _, j) in &order[n + 1..] {
                if start > end {
                    break;
                }
                let (q, other) = &self.parts[j as usize];
                let (at, s) = ball(q);
                if organ == other || center.distance_squared(at) > (r + s) * (r + s) {
                    continue;
                }
                let (x, y) = nearest(p, q);
                if x.distance(y) < 2.0 * (p.radius + q.radius) {
                    self.pairs.push((i, j));
                }
            }
        }
    }

    /// Call `visit(organ, organ, point, point, radii)` for each near pair.
    fn contacts(&self, mut visit: impl FnMut(usize, usize, Vec3, Vec3, f32)) {
        for &(i, j) in &self.pairs {
            let ((p, a), (q, b)) = (&self.parts[i as usize], &self.parts[j as usize]);
            let (x, y) = nearest(p, q);
            visit(*a, *b, x, y, p.radius + q.radius);
        }
    }
}

const AZIMUTHS: usize = 96;
const DISTANCES: usize = 32;

/// The inner side of the petals: for each azimuth and distance from the flower
/// center, the smallest angle from the axis.
struct Walls {
    center: Vec3,
    reach: f32,
    angles: Vec<f32>,
}

impl Walls {
    fn new(petals: &Mesh, organs: &[Organ]) -> Self {
        let center = organs.iter().map(Organ::base).sum::<Vec3>() / organs.len() as f32;
        // Petals are only important as far as the organs go.
        let reach = organs
            .iter()
            .map(|o| o.base().distance(center) + o.reach)
            .fold(1e-3, f32::max);
        let mut walls = Self {
            center: Vec3::Y * center.y,
            reach,
            angles: vec![f32::INFINITY; AZIMUTHS * DISTANCES],
        };
        for t in petals.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| petals.positions[i as usize]);
            let near = [a, b, c]
                .iter()
                .map(|p| p.distance(walls.center))
                .fold(f32::INFINITY, f32::min);
            if near > reach {
                continue;
            }
            let size = a.distance(b).max(b.distance(c)).max(c.distance(a));
            let cells = (size / near.max(0.3 * reach) * AZIMUTHS as f32 / TAU)
                .max(size / reach * DISTANCES as f32);
            let n = (cells.ceil() as usize).clamp(1, 10);
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    let (azimuth, distance, angle) = walls.polar(a + (b - a) * u + (c - a) * v);
                    if let Some(cell) = walls.cell(azimuth, distance) {
                        walls.angles[cell] = walls.angles[cell].min(angle);
                    }
                }
            }
        }
        walls
    }

    fn polar(&self, p: Vec3) -> (f32, f32, f32) {
        let d = p - self.center;
        let distance = d.length();
        let angle = (d.y / distance.max(1e-6)).clamp(-1.0, 1.0).acos();
        (d.z.atan2(d.x), distance, angle)
    }

    fn cell(&self, azimuth: f32, distance: f32) -> Option<usize> {
        let row = (distance / self.reach * (DISTANCES - 1) as f32).round() as usize;
        let col = (azimuth.rem_euclid(TAU) / TAU * AZIMUTHS as f32) as usize % AZIMUTHS;
        (row < DISTANCES).then_some(row * AZIMUTHS + col)
    }

    /// How far, as an angle, a ball at `p` is behind the petals. Negative = in
    /// front of them. `None` where there is no petal.
    fn depth(&self, p: Vec3, radius: f32) -> Option<f32> {
        let (azimuth, distance, angle) = self.polar(p);
        // All organs meet at the center.
        if distance < 0.15 * self.reach {
            return None;
        }
        let step = TAU / AZIMUTHS as f32;
        let wall = [-step, 0.0, step]
            .iter()
            .filter_map(|s| self.cell(azimuth + s, distance))
            .map(|c| self.angles[c])
            .fold(f32::INFINITY, f32::min);
        wall.is_finite()
            .then(|| angle + 1.3 * radius / distance - wall)
    }

    /// Points along an organ in flower space, from its attachment to its tip.
    fn samples(organ: &Organ) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let base = organ.base();
        organ
            .posed()
            .flat_map(move |c| [0.25, 0.5, 0.75, 1.0].map(|t| (base + c.a.lerp(c.b, t), c.radius)))
    }

    /// Organs outside of the petals, for example in a double flower, stay there.
    fn is_inside(&self, organ: &Organ) -> bool {
        let (mut inside, mut outside) = (0, 0);
        for (p, _) in Self::samples(organ) {
            match self.depth(p, 0.0) {
                Some(d) if d > 0.0 => outside += 1,
                _ => inside += 1,
            }
        }
        inside >= outside
    }

    fn push_back(&self, organ: &Organ, spread: &mut (Vec3, f32)) {
        let deepest = Self::samples(organ)
            .filter_map(|(p, r)| self.depth(p, r).map(|d| (d, p)))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((depth, p)) = deepest.filter(|d| d.0 > 0.0) {
            let d = p - self.center;
            // Along the sphere, to the flower axis.
            let inward = (Vec3::Y - d * (d.y / d.length_squared())).normalize_or_zero();
            let push = inward * (depth.min(0.3) * d.length());
            spread.0 += Organ::rotation(p - organ.base(), push);
            spread.1 += 1.0;
        }
    }

    /// Largest size at which the organ ends before the petals.
    fn free_size(&self, organ: &Organ) -> f32 {
        let base = organ.base();
        let length = organ.reach;
        for (p, _) in Self::samples(organ) {
            if self.depth(p, 0.0).is_some_and(|d| d > 0.02) {
                return (0.85 * p.distance(base) / length).clamp(MIN_SIZE, 1.0);
            }
        }
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stalk(x: f32, lean: f32) -> Organ {
        let matrix = Mat4::from_translation(Vec3::X * x) * Mat4::from_rotation_z(lean);
        let part = Capsule {
            a: Vec3::ZERO,
            b: Vec3::Y * 2.0,
            radius: 0.08,
        };
        Organ::new(matrix, &[part], 1.0, true)
    }

    fn gap(organs: &[Organ]) -> f32 {
        let [p, q] = [0, 1].map(|i| {
            let at = |y: f32| organs[i].matrix.transform_point3(Vec3::Y * y);
            Capsule {
                a: at(0.0),
                b: at(2.0),
                radius: 0.08,
            }
        });
        let (x, y) = nearest(&p, &q);
        x.distance(y)
    }

    #[test]
    fn crossed_organs_separate() {
        let mut organs = [stalk(-0.3, -0.3), stalk(0.3, 0.3)];
        assert!(gap(&organs) < 0.01);
        separate(&mut organs, &Mesh::default());
        assert!(gap(&organs) > 0.15, "{}", gap(&organs));
        // The attachment does not move.
        assert!((organs[0].base() - Vec3::X * -0.3).length() < 1e-4);
    }

    #[test]
    fn organ_returns_to_the_inside_of_a_petal() {
        // A cup around the axis.
        let cup = Mesh::from_grid(24, 8, true, |c, r| {
            let (sin, cos) = (c as f32 / 24.0 * TAU).sin_cos();
            let y = r as f32 * 0.4;
            (Vec3::new(0.8 * cos, y, 0.8 * sin), Vec3::ONE)
        });
        let mut organs = [stalk(0.0, -0.6)];
        let tip = |o: &Organ| {
            let p = o.matrix.transform_point3(Vec3::Y * 2.0);
            p.x.hypot(p.z)
        };
        assert!(tip(&organs[0]) > 1.0);
        separate(&mut organs, &cup);
        assert!(tip(&organs[0]) < 0.8);
    }
}
