//! Leaves and bracts to mesh, and how they join the stem.

use crate::layout::{Blade, Layout};
use crate::spacing::{Blooms, Space};
use floraison_components::{petal, PetalParams};
use floraison_core::{
    bent_spine, lerp, noise, smoothstep, Bend, Frame, Mat4, Mesh, Polyline, Quat, Surface, Vec3,
};
use std::collections::HashMap;
use std::f32::consts::PI;

/// Variants of the same flower or leaf, so that no two neighbors are equal.
pub(crate) const VARIANTS: u32 = 4;

/// How a blade starts.
#[derive(Debug, Clone, Copy)]
pub enum Base {
    /// On nothing, or on the end of a stem.
    Free,
    /// Around the stem, as for a tulip. The base is not wider than the limit.
    Clasp(Clasp, f32),
    /// On a stalk of its own, as for most leaves.
    Stalk(Petiole),
}

/// Division of a leaf.
#[derive(Debug, Clone, Copy)]
pub struct Leaflets {
    count: u32,
    /// 0 = pairs along a midrib, 1 = all from one point.
    fan: f32,
}

impl Default for Leaflets {
    fn default() -> Self {
        Self::new(1, 0.0)
    }
}

impl Leaflets {
    pub fn new(count: u32, fan: f32) -> Self {
        Self {
            count: count.clamp(1, 41),
            fan: fan.clamp(0.0, 1.0),
        }
    }

    /// Distance between the pairs on the midrib.
    fn gap(self, leaflet: &PetalParams) -> f32 {
        1.15 * leaflet.width * (1.0 - self.fan)
    }

    /// Length of the midrib below the end leaflet.
    pub fn midrib(self, leaflet: &PetalParams) -> f32 {
        (self.count / 2) as f32 * self.gap(leaflet)
    }

    /// All the leaflets, in the space of a simple blade.
    fn mesh(self, leaflet: &PetalParams, color: Vec3, radius: f32, coarse: bool) -> Mesh {
        if self.count == 1 {
            return petal::generate(leaflet);
        }
        let pairs = self.count / 2;
        let length = self.midrib(leaflet);
        let bend = Bend {
            curl: 0.6 * leaflet.curl,
            ..Default::default()
        };
        let steps = if coarse { 2 } else { 8 };
        let rib = Polyline::from_frames(bent_spine(length.max(1e-3), &bend, steps));
        let mut mesh = Mesh::default();
        if self.fan < 0.99 {
            let segments = if coarse { 3 } else { 5 };
            let tube = Mesh::tube(rib.frames(), segments, color, |t| {
                radius * lerp(0.8, 0.35, t)
            });
            mesh.append(&tube.made_of(Surface::Stem));
        }
        let organ = petal::generate(leaflet);
        // A fan opens more when it has more leaflets.
        let widest = (0.55 * pairs as f32 + 0.45).min(2.75);
        for pair in 0..pairs {
            // 0 = at the stalk, 1 = near the end.
            let t = pair as f32 / pairs as f32;
            let base = rib.at(t);
            let fanned = widest * (1.0 - t);
            let angle = lerp(1.0 - 0.25 * t, fanned, self.fan);
            // The lowest and the highest ones are smaller.
            let size = 1.0 - 0.3 * (2.0 * t - 0.8).powi(2).min(1.0);
            for side in [-1.0, 1.0] {
                let place = 7 * pair + u32::from(side > 0.0);
                let angle = side * (angle + 0.09 * noise(place, 81));
                let droop = -0.18 + 0.16 * noise(place, 82);
                let frame = Frame {
                    position: base.position,
                    rotation: base.rotation
                        * Quat::from_rotation_z(-angle)
                        * Quat::from_rotation_x(droop),
                };
                let size = size * (1.0 + 0.08 * noise(place, 83));
                mesh.append_transformed(&organ, &frame.matrix(size));
            }
        }
        if self.count % 2 == 1 {
            mesh.append_transformed(&organ, &rib.at(1.0).matrix(1.0));
        }
        mesh
    }
}

/// The part of a stem where a blade is attached.
#[derive(Debug, Clone, Copy)]
pub struct Clasp {
    pub center: Vec3,
    pub axis: Vec3,
    pub radius: f32,
}

impl Clasp {
    /// Point on the surface of the stem where a blade with this `rotation` starts.
    pub fn surface(&self, rotation: Quat) -> Vec3 {
        let out = rotation * (Vec3::Y - Vec3::Z);
        let out = (out - self.axis * out.dot(self.axis)).normalize_or_zero();
        self.center + out * self.radius
    }
}

/// Stalk of a leaf, in the units of the blade.
#[derive(Debug, Clone, Copy)]
pub struct Petiole {
    pub length: f32,
    pub radius: f32,
    pub color: Vec3,
}

impl Petiole {
    /// `length` is a fraction of the blade. The stalk is thinner than the stem.
    pub fn new(shape: &PetalParams, length: f32, stem: f32, stem_color: Vec3) -> Self {
        Self {
            length: length.max(0.0) * shape.length,
            radius: (0.022 * shape.length).min(0.5 * stem),
            color: shape.color.lerp(stem_color, 0.5),
        }
    }
}

/// The mesh of a blade before it is placed.
fn organ(blade: &Blade, coarse: bool) -> Mesh {
    let variant = blade.variant % VARIANTS;
    let leaflets = blade.leaflets;
    let mut shape = blade.shape.varied(1.0, variant + 1);
    shape.curl += 0.2 * noise(variant, 77);
    if coarse {
        let most = if leaflets.count > 1 { 3 } else { 4 };
        shape.resolution = shape.resolution.min(most);
    }
    match &blade.base {
        Base::Free => {}
        Base::Clasp(_, limit) => shape.base_width = shape.base_width.min(*limit),
        Base::Stalk(petiole) => return stalked(shape, petiole, leaflets, variant, coarse),
    }
    petal::generate(&shape)
}

/// Turn the leaves that go through a flower or its stalk to a free place. A leaf
/// turns around the stem, or bends down.
pub(crate) fn avoid_flowers(layout: &mut Layout, blooms: &Blooms) {
    const TURNS: [f32; 11] = [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9, 1.3, -1.3, 1.8, -1.8];
    const TILTS: [f32; 4] = [0.0, 0.25, 0.5, 0.8];
    if layout.foliage.iter().all(|b| b.node.is_none()) {
        return;
    }
    let mut balls: Vec<(Vec3, f32)> = Vec::new();
    for site in &layout.sites {
        balls.extend(blooms.balls(site));
        let Some(stem) = site.stalk.map(|i| &layout.stems[i]) else {
            continue;
        };
        // The end at the main stem is not an obstacle.
        for (pair, r) in stem.frames.windows(2).zip(&stem.radii).skip(1) {
            let (a, b) = (pair[0].position, pair[1].position);
            balls.extend([(a, *r), (a.lerp(b, 0.5), *r)]);
        }
    }
    let largest = balls.iter().map(|b| b.1).fold(1e-3, f32::max);
    let mut flowers = Space::new(1.3 * largest);
    for (c, r) in balls {
        flowers.add(c, r);
    }
    let mut leaves = Space::new(0.3);
    for blade in &mut layout.foliage {
        let Some(node) = blade.node else {
            continue;
        };
        let mesh = organ(blade, true);
        let place = |turn: f32, tilt: f32| {
            let out = blade.matrix.transform_vector3(Vec3::Y - Vec3::Z);
            let side = node.axis.cross(out).normalize_or(Vec3::X);
            // A positive angle around `side` goes from the axis to the outside.
            let turn = Quat::from_axis_angle(node.axis, turn) * Quat::from_axis_angle(side, tilt);
            Mat4::from_translation(node.center)
                * Mat4::from_quat(turn)
                * Mat4::from_translation(-node.center)
                * blade.matrix
        };
        let points = |matrix: Mat4| {
            let points = mesh.positions.iter();
            points.map(move |p| matrix.transform_point3(*p))
        };
        let count = mesh.positions.len() as f32;
        let hits = |matrix: Mat4, space: &Space, margin: f32| {
            let hit = |p: &Vec3| !space.is_free(*p, margin, 1.0);
            points(matrix).filter(hit).count() as f32 / count
        };
        let margin = 0.03 * blade.shape.length;
        if hits(blade.matrix, &flowers, margin) > 0.0 {
            let mut best = (f32::MAX, blade.matrix);
            for tilt in TILTS {
                for turn in TURNS {
                    let matrix = place(turn, tilt);
                    let moved = 0.02 * (turn.abs() + 1.5 * tilt);
                    let cost = 5.0 * hits(matrix, &flowers, margin) + moved;
                    if cost < best.0 {
                        let cost = cost + 0.5 * hits(matrix, &leaves, margin);
                        if cost < best.0 {
                            best = (cost, matrix);
                        }
                    }
                }
            }
            blade.matrix = best.1;
        }
        for p in points(blade.matrix) {
            leaves.add(p, margin);
        }
    }
}

pub(crate) fn foliage(mesh: &mut Mesh, blades: &[Blade], coarse: bool) {
    let mut shapes: HashMap<(*const PetalParams, u32), Mesh> = HashMap::new();
    for blade in blades {
        let variant = blade.variant % VARIANTS;
        let key = (std::ptr::from_ref(blade.shape), variant);
        let organ = shapes.entry(key).or_insert_with(|| organ(blade, coarse));
        let start = mesh.vertex_count();
        let triangles = mesh.indices.len();
        mesh.append_transformed(organ, &blade.matrix);
        if let Base::Clasp(clasp, _) = &blade.base {
            if !coarse {
                wrap(mesh, start, triangles, clasp);
            }
        }
    }
}

/// A blade on its stalk. The stalk continues below the blade as its main vein.
fn stalked(
    mut shape: PetalParams,
    petiole: &Petiole,
    leaflets: Leaflets,
    variant: u32,
    coarse: bool,
) -> Mesh {
    let r = petiole.radius;
    shape.base_width = shape.base_width.min(2.2 * r);
    // The stalk starts steeper than the leaf and bends out to it.
    let arch = 0.55 + 0.2 * noise(variant, 78);
    let bend = Bend {
        curl: -arch / PI,
        ..Default::default()
    };
    let turn = Quat::from_rotation_x(arch);
    let steps = if coarse { 2 } else { 6 };
    let mut frames: Vec<Frame> = bent_spine(petiole.length, &bend, steps)
        .into_iter()
        .map(|f| Frame {
            position: turn * f.position,
            rotation: turn * f.rotation,
        })
        .collect();
    let end = frames[steps];
    // The blade hangs a little from the end of the stalk.
    let joint = Quat::from_rotation_x(-0.22 + 0.15 * noise(variant, 79))
        * Quat::from_rotation_y(0.25 * noise(variant, 80));
    let joint = Frame {
        position: end.position,
        rotation: (end.rotation * joint).normalize(),
    };
    // It starts inside of the stem.
    let start = frames[0];
    frames[0].position = start.position - start.direction() * r;
    // The midrib of a compound leaf replaces the vein.
    if !coarse && leaflets.count == 1 {
        let vein = shape.spine();
        for i in 1..=6 {
            let f = vein.at(0.1 * i as f32);
            frames.push(Frame {
                position: joint.point(f.position - f.rotation * Vec3::Z * (0.3 * r)),
                rotation: joint.rotation * f.rotation,
            });
        }
    }
    let last = (frames.len() - 1) as f32;
    let width = |t: f32| {
        let i = t * last;
        let on_stalk = (i / steps as f32).min(1.0);
        let on_blade = ((i - steps as f32) / 6.0).max(0.0);
        // Wider where it joins the stem.
        let foot = 0.7 * (1.0 - on_stalk).powi(4);
        r * (lerp(1.0, 0.8, on_stalk) + foot) * lerp(1.0, 0.15, on_blade)
    };
    let pale = shape.color.lerp(Vec3::new(0.72, 0.78, 0.5), 0.35);
    let mut mesh = Mesh::tube(&frames, if coarse { 3 } else { 6 }, petiole.color, width)
        .shaded(|uv, color| color.lerp(pale, smoothstep((uv.y * last / steps as f32 - 0.6) / 0.6)))
        .made_of(Surface::Stem);
    let blade = leaflets.mesh(&shape, petiole.color.lerp(pale, 0.4), r, coarse);
    mesh.append_transformed(&blade, &joint.matrix(1.0));
    mesh
}

/// Lay the base of the last blade around its stem, and move the rest of it out
/// of the stem. `start` and `triangles` are its first vertex and index.
fn wrap(mesh: &mut Mesh, start: usize, triangles: usize, clasp: &Clasp) {
    let radius = 1.05 * clasp.radius;
    let uvs = &mesh.uvs[start..];
    let cols = uvs.iter().take_while(|uv| uv.y == 0.0).count() - 1;
    let points = &mut mesh.positions[start..];
    let base = points[cols / 2];
    let radial = |p: Vec3| {
        let d = p - clasp.center;
        let height = d.dot(clasp.axis);
        (height, d - clasp.axis * height)
    };
    let out = radial(base)
        .1
        .normalize_or(clasp.axis.any_orthonormal_vector());
    let side = clasp.axis.cross(out);
    let width = points[0].distance(points[cols]);
    // An upright leaf stays at the stem for some time, a flat one does not.
    let grows = (points[(points.len() / (cols + 1) / 4) * (cols + 1) + cols / 2] - base)
        .normalize_or_zero()
        .dot(clasp.axis)
        .max(0.0);
    let reach = (1.8 * width * grows).max(4.0 * clasp.radius);

    for row in points.chunks_mut(cols + 1) {
        let middle = row[cols / 2];
        let far = middle.distance(base) / reach;
        if far > 3.0 {
            break;
        }
        let hold = 1.0 - smoothstep(far);
        for p in row {
            let (height, _) = radial(*p);
            let angle = ((*p - middle).dot(side) / radius).clamp(-2.7, 2.7);
            let around = out * angle.cos() + side * angle.sin();
            let on_stem = clasp.center + clasp.axis * height + around * radius;
            *p = p.lerp(on_stem, hold);
            let (height, from_axis) = radial(*p);
            if from_axis.length() < radius {
                let push = from_axis.normalize_or(out) * radius;
                *p = clasp.center + clasp.axis * height + push;
            }
        }
    }

    let mut normals = vec![Vec3::ZERO; mesh.positions.len() - start];
    for t in mesh.indices[triangles..].chunks(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize]);
        let normal = (b - a).cross(c - a);
        for i in t {
            normals[*i as usize - start] += normal;
        }
    }
    for (n, new) in mesh.normals[start..].iter_mut().zip(normals) {
        *n = new.normalize_or(*n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf(count: u32, fan: f32) -> Mesh {
        let leaflet = PetalParams::default();
        Leaflets::new(count, fan).mesh(&leaflet, Vec3::ONE, 0.03, false)
    }

    fn height(mesh: &Mesh) -> (f32, f32) {
        let ys = mesh.positions.iter().map(|p| p.y);
        ys.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)))
    }

    #[test]
    fn feather_is_longer_than_a_hand() {
        let (feather, hand) = (leaf(9, 0.0), leaf(9, 1.0));
        assert!(height(&feather).1 > 1.8 * height(&hand).1);
        // The outer leaflets of a hand point backward.
        assert!(height(&hand).0 < -1.0);
        assert!(height(&feather).0 > -0.5);
    }

    #[test]
    fn each_leaflet_is_one_blade() {
        let blade = leaf(1, 0.0).vertex_count();
        assert_eq!(leaf(7, 1.0).vertex_count(), 7 * blade);
        assert_eq!(leaf(6, 1.0).vertex_count(), 6 * blade);
    }

    #[test]
    fn compound_leaves_are_symmetric_and_finite() {
        for fan in [0.0, 0.5, 1.0] {
            let mesh = leaf(11, fan);
            assert!(mesh.positions.iter().all(|p| p.is_finite()));
            let mean = mesh.positions.iter().map(|p| p.x).sum::<f32>();
            assert!(
                (mean / mesh.vertex_count() as f32).abs() < 0.15,
                "fan {fan}"
            );
        }
    }

    #[test]
    fn leaves_turn_away_from_flowers() {
        use crate::{InflorescenceParams, LeafParams, Pattern};
        use floraison_components::FlowerParams;
        let p = InflorescenceParams {
            pattern: Pattern::Raceme,
            branch_count: 6,
            leaves: Some(LeafParams {
                count: 6,
                start: 0.5,
                end: 0.9,
                ..Default::default()
            }),
            ..Default::default()
        };
        let stages = [FlowerParams::default()];
        let blooms = Blooms::new(&stages, Some(&p), 1.0, 0.0);
        let hits = |layout: &Layout| {
            let mut flowers = Space::new(3.0);
            for (c, r) in layout.sites.iter().flat_map(|s| blooms.balls(s)) {
                flowers.add(c, r);
            }
            let inside = |b: &Blade| {
                let mesh = organ(b, true);
                let points = mesh.positions.iter();
                let points = points.map(|p| b.matrix.transform_point3(*p));
                points.filter(|p| !flowers.is_free(*p, 0.0, 1.0)).count()
            };
            layout.foliage.iter().map(inside).sum::<usize>()
        };
        let mut layout = crate::layout(&p, None);
        let before = hits(&layout);
        avoid_flowers(&mut layout, &blooms);
        assert!(before > 0 && 2 * hits(&layout) < before);
    }
}
