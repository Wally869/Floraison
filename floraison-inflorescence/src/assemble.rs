//! Layout to mesh.

use crate::layout::{Blade, Clasp, Layout, Stem};
use crate::spacing::Bloom;
use crate::tree::{fallen_petals, layout_tree};
use crate::{layout, InflorescenceParams, TreeParams};
use floraison_components::{flower, petal, FlowerParams, PetalParams};
use floraison_core::{lerp, noise, smoothstep, Frame, Mesh, Polyline, Vec3};
use std::collections::HashMap;

/// Steps between a closed bud and an open flower, and up to full wilting.
const OPEN_STEPS: f32 = 6.0;
const WILT_STEPS: f32 = 3.0;
/// Variants of the same flower or leaf, so that no two neighbors are equal.
const VARIANTS: u32 = 4;

/// Generate the complete plant.
///
/// With `tree`, each blossom on the tree is one flower, or one `inflorescence`.
///
/// `stages` holds flower models in ascending order of age, as in the paper:
/// each one gets an equal share of the age range. With only one model, it is
/// the open flower and the younger stages come from [`FlowerParams::at_stage`].
pub fn assemble(
    inflorescence: Option<&InflorescenceParams>,
    tree: Option<&TreeParams>,
    stages: &[FlowerParams],
) -> Mesh {
    let open = stages.last().expect("at least one flower model");
    let bloom = Bloom::measure(open);
    let layout = match (tree, inflorescence) {
        (Some(tree), _) => layout_tree(tree, inflorescence, &bloom),
        (None, Some(params)) => layout(params, Some(&bloom)),
        (None, None) => {
            // The same orientation as at the end of a stem.
            let up = Frame::facing(Vec3::ZERO, Vec3::Y).matrix(1.0);
            let mut mesh = Mesh::default();
            mesh.append_transformed(&flower::generate(open), &up);
            return mesh;
        }
    };
    let (distribution, wilting) = match (tree, inflorescence) {
        (Some(tree), _) => (tree.bloom, 0.0),
        (None, Some(params)) => (params.age_distribution, params.wilting),
        (None, None) => (1.0, 0.0),
    };

    // Fewer triangles per flower when there are many flowers.
    let count = layout.sites.len().max(1) as f32;
    // On a tree they are also far from the camera.
    let (full, least): (f32, f32) = if tree.is_some() {
        (20.0, 0.13)
    } else {
        (40.0, 0.3)
    };
    let detail = (full / count).powf(0.4).clamp(least, 1.0);
    let variants = match count as u32 {
        // Each flower is different.
        0..=12 => 12,
        _ => VARIANTS,
    };

    let mut mesh = layout.wood.clone();
    stems(&mut mesh, &layout);
    let mut ranges = Vec::with_capacity(layout.sites.len());

    let mut flowers: HashMap<(usize, u32, u32, u32), Mesh> = HashMap::new();
    for (i, site) in layout.sites.iter().enumerate() {
        let (age, wilt) = distribute(site.age, distribution, wilting);
        // Not in order, or neighbors on a spiral would repeat.
        let variant = (i as u32).wrapping_mul(0x9E37_79B1) >> 8;
        let variant = if count as u32 <= variants {
            i as u32
        } else {
            variant % variants
        };
        let key = if stages.len() > 1 {
            let index = (age * stages.len() as f32) as usize;
            (index.min(stages.len() - 1), 0, 0, variant)
        } else {
            let openness = smoothstep(age / 0.6);
            let wilt = (wilt * WILT_STEPS).round() as u32;
            (0, (openness * OPEN_STEPS).round() as u32, wilt, variant)
        };
        let flower = flowers.entry(key).or_insert_with(|| {
            let mut model = stages[key.0].with_detail(detail);
            model.diagram.jitter.seed = model.diagram.jitter.seed.wrapping_add(variant);
            if stages.len() == 1 {
                let (open, wilt) = (key.1 as f32 / OPEN_STEPS, key.2 as f32 / WILT_STEPS);
                model = model.at_stage(open, wilt);
            }
            flower::generate(&model)
        });
        let start = mesh.vertex_count();
        mesh.append_transformed(flower, &site.frame.matrix(site.scale));
        ranges.push(start..mesh.vertex_count());
    }
    bloom.confine(&mut mesh.positions, &ranges, &layout.sites);

    // The stem starts at height 0. When flowers hang lower than that, the
    // ground is lower too, and the stem must reach it.
    let lowest = mesh.positions.iter().map(|p| p.y).fold(0.0, f32::min);
    let ground = if tree.is_some() { 0.0 } else { lowest };
    if ground < 0.0 {
        root(&mut mesh, &layout.stems[0], ground);
    }
    foliage(&mut mesh, &layout.foliage, layout.foliage.len() > 400);
    if let Some(tree) = tree {
        // The petal that a flower drops can be specific to its whorl.
        let whorl = open.diagram.petal_whorls.last();
        let petal = whorl.and_then(|w| w.shape.as_ref()).unwrap_or(&open.petal);
        litter(&mut mesh, &fallen_petals(tree, petal));
    }
    // Leaves and long chains of flowers lie on the ground, not in it.
    for p in &mut mesh.positions {
        p.y = p.y.max(ground);
    }
    mesh
}

/// Extend `stem` straight down to the height `ground`.
fn root(mesh: &mut Mesh, stem: &Stem, ground: f32) {
    let top = stem.frames[0].position;
    let line = Polyline::from_points(&[Vec3::new(top.x, ground, top.z), top]);
    let radius = stem.radii[0];
    let tube = Mesh::tube(line.frames(), 10, stem.color, |_| radius);
    mesh.append(&tube.made_of(stem.surface));
}

/// Fallen petals. Each one touches the ground and is flatter than on the flower.
fn litter(mesh: &mut Mesh, petals: &[Blade]) {
    const FLATTEN: f32 = 0.35;
    let start = mesh.vertex_count();
    foliage(mesh, petals, true);
    let stride = (mesh.vertex_count() - start) / petals.len().max(1);
    if stride == 0 {
        return;
    }
    for petal in mesh.positions[start..].chunks_mut(stride) {
        let low = petal.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        for p in petal {
            p.y = (p.y - low) * FLATTEN;
        }
    }
    for n in &mut mesh.normals[start..] {
        *n = Vec3::new(n.x * FLATTEN, n.y, n.z * FLATTEN).normalize_or(Vec3::Y);
    }
}

fn stems(mesh: &mut Mesh, layout: &Layout) {
    let widest = |s: &Stem| s.radii.iter().copied().fold(0.0, f32::max);
    let thickest = layout.stems.iter().map(widest).fold(1e-6, f32::max);
    let many = layout.stems.len() > 300;
    for stem in &layout.stems {
        let segments = match widest(stem) / thickest {
            r if r > 0.4 => 10,
            r if r > 0.1 || !many => 6,
            _ => 3,
        };
        let last = stem.radii.len() - 1;
        let tube = Mesh::tube(&stem.frames, segments, stem.color, |t| {
            stem.radii[(t * last as f32).round() as usize]
        });
        mesh.append(&tube.made_of(stem.surface));
    }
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

fn foliage(mesh: &mut Mesh, blades: &[Blade], coarse: bool) {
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
            petal::generate(&shape)
        });
        let start = mesh.vertex_count();
        let triangles = mesh.indices.len();
        mesh.append_transformed(organ, &blade.matrix);
        if let Some(clasp) = blade.clasp.as_ref().filter(|_| !coarse) {
            wrap(mesh, start, triangles, clasp);
        }
    }
}

/// Shift the natural age by the user control. Returns `(age, wilt)`.
fn distribute(age: f32, distribution: f32, wilting: f32) -> (f32, f32) {
    let d = distribution.clamp(0.0, 1.0) * 2.0;
    let wilt = wilting.clamp(0.0, 1.0) * smoothstep((age - 0.6) / 0.4);
    if d < 1.0 {
        (age * d, wilt * d)
    } else {
        (lerp(age, 1.0, d - 1.0), wilt * (2.0 - d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LeafParams, Pattern};
    use floraison_components::diagram::Jitter;

    #[test]
    fn leaf_base_lies_around_the_stem() {
        // A base 6 times wider than the stem, as of a tulip.
        let params = InflorescenceParams {
            pattern: Pattern::Solitary,
            irregularity: 0.0,
            stem_width: 0.1,
            leaves: Some(LeafParams {
                count: 3,
                start: 0.1,
                shape: PetalParams {
                    base_width: 1.2,
                    width: 1.5,
                    ..LeafParams::default().shape
                },
                ..Default::default()
            }),
            ..Default::default()
        };
        let layout = layout(&params, None);
        for blade in &layout.foliage {
            let mut mesh = Mesh::default();
            foliage(&mut mesh, std::slice::from_ref(blade), false);
            let out = |p: &Vec3| p.x.hypot(p.z);
            // The stem is thinner at the top leaf.
            let stem = 0.99 * blade.clasp.unwrap().radius;
            assert!(mesh.positions.iter().all(|p| out(p) > stem));
            let base = mesh.uvs.iter().take_while(|uv| uv.y == 0.0).count();
            assert!(mesh.positions[..base].iter().all(|p| out(p) < 0.12));
        }
    }

    #[test]
    fn age_distribution_end_points() {
        assert_eq!(distribute(0.7, 0.0, 1.0).0, 0.0);
        assert_eq!(distribute(0.7, 0.5, 0.0), (0.7, 0.0));
        assert_eq!(distribute(0.7, 1.0, 1.0), (1.0, 0.0));
        assert!(distribute(1.0, 0.5, 1.0).1 > 0.99);
    }

    #[test]
    fn stages_split_the_age_range_as_in_the_paper() {
        let (young, old) = (Vec3::new(0.11, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.77));
        let stage = |color| {
            let mut f = FlowerParams::default();
            f.petal.color = color;
            f.diagram.jitter = Jitter::NONE;
            f
        };
        let params = InflorescenceParams::default();
        let mesh = assemble(Some(&params), None, &[stage(young), stage(old)]);
        let mean_height = |color: Vec3| {
            let ys: Vec<f32> = mesh
                .positions
                .iter()
                .zip(&mesh.colors)
                .filter(|(_, c)| **c == color)
                .map(|(p, _)| p.y)
                .collect();
            assert!(!ys.is_empty());
            ys.iter().sum::<f32>() / ys.len() as f32
        };
        // Raceme: young flowers are on the upper half.
        assert!(mean_height(young) > mean_height(old));
    }

    #[test]
    fn every_pattern_gives_a_valid_mesh() {
        for pattern in [
            Pattern::Solitary,
            Pattern::Raceme,
            Pattern::Spike,
            Pattern::Corymb,
            Pattern::Umbel,
            Pattern::Dichasium,
            Pattern::Drepanium,
        ] {
            let params = InflorescenceParams {
                pattern,
                tropism: -0.7,
                axis_bend: 0.5,
                wilting: 1.0,
                leaves: Some(LeafParams::default()),
                bract: Some(PetalParams::sepal()),
                ..Default::default()
            };
            let mesh = assemble(Some(&params), None, &[FlowerParams::default()]);
            assert!(mesh.triangle_count() > 0, "{pattern:?}");
            assert!(mesh.positions.iter().all(|p| p.is_finite()), "{pattern:?}");
        }
    }

    #[test]
    fn plants_stand_on_the_ground() {
        let flowers = [FlowerParams::default()];
        let low = |mesh: &Mesh| mesh.positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        // The flowers hang far below the start of the stem.
        let color = Vec3::new(0.9, 0.1, 0.33);
        let drooping = InflorescenceParams {
            peduncle_length: 0.5,
            branch_length_bottom: 6.0,
            angle_bottom: 120.0,
            stem_color: color,
            ..Default::default()
        };
        let mesh = assemble(Some(&drooping), None, &flowers);
        assert!(low(&mesh) < -1.0);
        let stem = mesh.positions.iter().zip(&mesh.colors);
        let base = stem
            .filter(|(p, c)| **c == color && p.x.hypot(p.z) < 0.2)
            .map(|(p, _)| p.y)
            .fold(f32::MAX, f32::min);
        assert_eq!(base, low(&mesh));

        let petal = Vec3::new(0.2, 0.9, 0.77);
        let mut flower = FlowerParams::default();
        flower.petal.color = petal;
        flower.diagram.jitter = Jitter::NONE;
        let tree = TreeParams {
            density: 100,
            blossoms: 0,
            leaf_count: 0,
            fallen_petals: 50,
            stems: 3,
            ..Default::default()
        };
        let with = assemble(None, Some(&tree), &[flower.clone()]);
        let bare = TreeParams {
            fallen_petals: 0,
            ..tree
        };
        let trunk = assemble(None, Some(&bare), &[flower]);
        assert_eq!(low(&trunk), 0.0);
        let litter = &with.positions[trunk.vertex_count()..];
        for petal in litter.chunks(litter.len() / 50) {
            let low = petal.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            let high = petal.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            assert_eq!(low, 0.0);
            assert!(high < 0.4, "{high}");
        }
    }

    #[test]
    fn a_tree_carries_flowers_or_inflorescences() {
        let tree = TreeParams {
            density: 150,
            blossoms: 60,
            ..Default::default()
        };
        let umbel = InflorescenceParams {
            pattern: Pattern::Umbel,
            branch_count: 3,
            ..Default::default()
        };
        let flowers = [FlowerParams::default()];
        let single = assemble(None, Some(&tree), &flowers);
        let umbels = assemble(Some(&umbel), Some(&tree), &flowers);
        assert!(umbels.triangle_count() > single.triangle_count());
        assert!(umbels.positions.iter().all(|p| p.is_finite()));
    }

    #[test]
    fn partial_json_uses_the_defaults() {
        let p: InflorescenceParams =
            serde_json::from_str(r#"{"pattern":"Umbel","sub":{"pattern":"Umbel"}}"#).unwrap();
        assert_eq!(p.branch_count, InflorescenceParams::default().branch_count);
        assert!(p.sub.is_some());
    }
}
