//! Leaves and bracts to mesh, and how they join the stem.

use crate::layout::Blade;
use floraison_components::{petal, PetalParams};
use floraison_core::{bent_spine, lerp, noise, smoothstep, Bend, Frame, Mesh, Quat, Surface, Vec3};
use std::collections::HashMap;
use std::f32::consts::PI;

/// Variants of the same shape, so that no two neighbors are equal.
const VARIANTS: u32 = 4;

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

/// The part of a stem where a blade is attached.
#[derive(Debug, Clone, Copy)]
pub struct Clasp {
    pub center: Vec3,
    pub axis: Vec3,
    pub radius: f32,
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

pub(crate) fn foliage(mesh: &mut Mesh, blades: &[Blade], coarse: bool) {
    let mut shapes: HashMap<(*const PetalParams, u32), Mesh> = HashMap::new();
    for blade in blades {
        let variant = blade.variant % VARIANTS;
        let key = (std::ptr::from_ref(blade.shape), variant);
        let organ = shapes.entry(key).or_insert_with(|| {
            let mut shape = blade.shape.varied(1.0, variant + 1);
            shape.curl += 0.2 * noise(variant, 77);
            if coarse {
                shape.resolution = shape.resolution.min(4);
            }
            match &blade.base {
                Base::Free => petal::generate(&shape),
                Base::Clasp(_, limit) => {
                    shape.base_width = shape.base_width.min(*limit);
                    petal::generate(&shape)
                }
                Base::Stalk(petiole) => stalked(shape, petiole, variant, coarse),
            }
        });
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
fn stalked(mut shape: PetalParams, petiole: &Petiole, variant: u32, coarse: bool) -> Mesh {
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
    if !coarse {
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
    mesh.append_transformed(&petal::generate(&shape), &joint.matrix(1.0));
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
