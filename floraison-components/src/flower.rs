//! Complete flower: floral diagram plus organ geometry.

use crate::diagram::{FloralDiagram, Whorl};
use crate::inner::{self, Capsule, Organ as Inner};
use crate::petal::{self, PetalParams};
use crate::pistil::{self, PistilParams};
use crate::receptacle::{self, ReceptacleParams};
use crate::stack::{Sheet, Stack};
use crate::stamen::{self, StamenParams};
use crate::tube::{self, TubeParams};
use floraison_core::{lerp, noise, Mat4, Mesh, Profile, Surface, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FlowerParams {
    pub diagram: FloralDiagram,
    pub receptacle: ReceptacleParams,
    pub pistil: PistilParams,
    pub stamen: StamenParams,
    pub petal: PetalParams,
    pub sepal: PetalParams,
    /// Fused petals: a bell, a trumpet or a crown.
    pub tube: Option<TubeParams>,
    /// Color of the petals in the bud. None = the petal color with some green.
    pub color_bud: Option<Vec3>,
}

impl Default for FlowerParams {
    fn default() -> Self {
        Self {
            diagram: FloralDiagram {
                petal_whorls: vec![Whorl {
                    tilt_angle: 1.2,
                    ..Default::default()
                }],
                stamen_whorls: vec![Whorl {
                    radius: 0.25,
                    tilt_angle: 0.4,
                    ..Default::default()
                }],
                pistil_whorls: vec![Whorl {
                    count: 1,
                    radius: 0.0,
                    ..Default::default()
                }],
                ..Default::default()
            },
            receptacle: ReceptacleParams::default(),
            pistil: PistilParams::default(),
            stamen: StamenParams::default(),
            petal: PetalParams::default(),
            sepal: PetalParams::sepal(),
            tube: None,
            color_bud: None,
        }
    }
}

/// Generate a flower with its base at the origin, facing +Y.
pub fn generate(params: &FlowerParams) -> Mesh {
    let mut mesh = receptacle::generate(&params.receptacle);
    let profile = params.receptacle.profile();
    let diagram = &params.diagram;

    let mut outer = Mesh::default();
    petals(&mut outer, params, &profile);
    if let Some(t) = &params.tube {
        let y = Profile::at(&profile, t.radius).y;
        outer.append_transformed(&tube::generate(t), &Mat4::from_translation(Vec3::Y * y));
    }

    let p = &params.pistil;
    let s = &params.stamen;
    let pistil_width = 2.0 * p.base_radius.max(p.ovary_radius).max(p.stigma_radius);
    let stamen_width = s.anther_width.max(2.0 * s.filament_radius);
    // Organs nearer to the center than all petals belong inside of them.
    let innermost = diagram
        .petal_whorls
        .iter()
        .map(|w| w.inner_radius.unwrap_or(w.radius).min(w.radius))
        .chain(params.tube.iter().map(|t| t.radius))
        .fold(1.0, f32::min);
    let mut organs = Vec::new();
    let mut salt = 0;
    let mut place = |whorls: &[Whorl], footprint: f32, parts: &[Capsule], mobility: f32| {
        for whorl in whorls {
            let placements = whorl.placements(&profile, footprint, &diagram.jitter, salt);
            salt += 1;
            let inside = whorl.radius <= innermost + 0.02;
            let new = |m: &Mat4| Inner::new(*m, parts, mobility, inside);
            organs.extend(placements.iter().map(new));
        }
        organs.len()
    };
    let pistils = place(&diagram.pistil_whorls, pistil_width, &p.capsules(), 0.15);
    place(&diagram.stamen_whorls, stamen_width, &s.capsules(), 1.0);
    inner::separate(&mut organs, &outer);

    let (pistils, stamens) = organs.split_at(pistils);
    for (organs, organ) in [
        (pistils, pistil::generate(p)),
        (stamens, stamen::generate(s)),
    ] {
        mesh.reserve_copies(&organ, organs.len());
        for placed in organs {
            mesh.append_transformed(&organ, &placed.matrix);
        }
    }
    mesh.append(&outer);
    mesh
}

/// Petals and sepals. Each one gets its own shape and lies over the ones that
/// are nearer to the flower center.
fn petals(mesh: &mut Mesh, params: &FlowerParams, profile: &Profile) {
    struct Organ {
        sheet: Sheet,
        order: f32,
        base: Vec3,
        surface: Surface,
        pouch: bool,
    }
    let diagram = &params.diagram;
    let jitter = &diagram.jitter;
    let mut organs = Vec::new();
    let mut seed = jitter.seed.wrapping_mul(0x9E37_79B9);
    let groups = [
        (0.0, &diagram.petal_whorls, &params.petal),
        // Sepals are outside of the petals, whatever their radius.
        (1.0, &diagram.sepal_whorls, &params.sepal),
    ];
    for (group, whorls, shared) in groups {
        for (index, whorl) in whorls.iter().enumerate() {
            let shape = whorl.shape.as_ref().unwrap_or(shared);
            let salt = 100 * (1 + group as u32) + index as u32;
            let placements = whorl.placements(profile, shape.base_width, jitter, salt);
            let count = placements.len().max(2) - 1;
            let inner = whorl.inner_radius.unwrap_or(whorl.radius);
            for (i, matrix) in placements.iter().enumerate() {
                seed = seed.wrapping_add(1);
                let shape = shape.varied(jitter.shape, seed);
                let mut sheet = petal::generate_sheet(&shape, seed);
                for p in &mut sheet.points {
                    *p = matrix.transform_point3(*p);
                }
                let base = matrix.transform_point3(Vec3::ZERO);
                organs.push(Organ {
                    sheet,
                    // In a ring, which petal is on top is random.
                    order: 2.0 * group
                        + lerp(inner, whorl.radius, i as f32 / count as f32)
                        + 0.002 * noise(seed, 9),
                    base,
                    surface: Surface::of_blade(shape.color),
                    pouch: shape.pouch > 0.5,
                });
            }
        }
    }
    if organs.is_empty() {
        return;
    }
    let height = organs.iter().map(|o| o.base.y).sum::<f32>() / organs.len() as f32;
    let center = Vec3::Y * height;
    let reach = organs
        .iter()
        .flat_map(|o| &o.sheet.points)
        .map(|p| p.distance(center))
        .fold(0.0, f32::max);
    let mut stack = Stack::new(center, reach);
    organs.sort_by(|a, b| a.order.total_cmp(&b.order));
    for organ in &mut organs {
        // A pouch is closed, so nothing can lie over it.
        if !organ.pouch {
            stack.add(&mut organ.sheet);
        }
        mesh.append(&organ.sheet.mesh().made_of(organ.surface));
    }
}

impl FlowerParams {
    /// Mix `color` into all the petals.
    fn tint_petals(&mut self, color: Vec3, amount: f32) {
        let own = self.diagram.petal_whorls.iter_mut();
        let shapes = own.filter_map(|w| w.shape.as_mut());
        for s in shapes.chain([&mut self.petal]) {
            s.color = s.color.lerp(color, amount);
            for c in [&mut s.color_base, &mut s.color_edge, &mut s.color_vein] {
                c.iter_mut().for_each(|c| *c = c.lerp(color, amount));
            }
        }
        if let Some(t) = &mut self.tube {
            t.color = t.color.lerp(color, amount);
            t.color_throat = t.color_throat.lerp(color, amount);
        }
    }

    /// Apply `f` to each petal-like shape, shared or per whorl.
    fn for_each_shape(&mut self, mut f: impl FnMut(&mut PetalParams)) {
        f(&mut self.petal);
        f(&mut self.sepal);
        for whorl in self
            .diagram
            .petal_whorls
            .iter_mut()
            .chain(&mut self.diagram.sepal_whorls)
        {
            if let Some(shape) = &mut whorl.shape {
                f(shape);
            }
        }
    }

    /// The same flower at another developmental stage.
    ///
    /// The paper uses separate models per age and gives gradual development as
    /// a limitation. Here the parameters are continuous, so they can morph.
    ///
    /// - `openness`: 0 = closed bud, 1 = unchanged.
    /// - `wilt`: 0 = unchanged, 1 = brown and collapsed.
    pub fn at_stage(&self, openness: f32, wilt: f32) -> Self {
        let mut p = self.clone();
        let o = openness.clamp(0.0, 1.0);
        let w = wilt.clamp(0.0, 1.0);
        if o < 1.0 {
            let green = Vec3::new(0.5, 0.65, 0.35);
            let (bud, most) = self.color_bud.map_or((green, 0.45), |c| (c, 1.0));
            p.tint_petals(bud, most * (1.0 - o));
            let sepals = p.diagram.sepal_whorls.iter_mut();
            for s in sepals
                .filter_map(|w| w.shape.as_mut())
                .chain([&mut p.sepal])
            {
                s.color = s.color.lerp(green, 0.45 * (1.0 - o));
            }
            p.for_each_shape(|s| {
                s.length *= lerp(0.45, 1.0, o);
                s.width *= lerp(0.6, 1.0, o);
                s.curl = lerp(0.18, s.curl, o);
                s.tip_curl *= o;
                s.cup = lerp(0.3, s.cup, o);
                s.lateral_curve *= o;
                s.ruffle_amp *= o;
                s.twist *= o;
            });
            for whorl in p
                .diagram
                .petal_whorls
                .iter_mut()
                .chain(&mut p.diagram.sepal_whorls)
                .chain(&mut p.diagram.stamen_whorls)
            {
                whorl.tilt_angle *= lerp(0.08, 1.0, o);
                whorl.inner_tilt = whorl.inner_tilt.map(|t| t * lerp(0.08, 1.0, o));
            }
            p.stamen.filament_length *= lerp(0.25, 1.0, o);
            p.stamen.curl *= o;
            p.stamen.tip_curl *= o;
            p.pistil.length *= lerp(0.25, 1.0, o);
            if let Some(t) = &mut p.tube {
                t.length *= lerp(0.5, 1.0, o);
                t.mouth_radius = lerp(t.throat_radius * 0.3, t.mouth_radius, o);
                t.throat_radius *= lerp(0.7, 1.0, o);
                t.rim_curl *= o;
                if o < 0.5 {
                    // The mouth of a bud is closed.
                    t.color_inside = None;
                }
            }
        }
        if w > 0.0 {
            let fade = |c: &mut Vec3| *c = c.lerp(Vec3::new(0.45, 0.33, 0.2), 0.7 * w);
            p.for_each_shape(|s| {
                s.length *= lerp(1.0, 0.85, w);
                s.width *= lerp(1.0, 0.7, w);
                s.tip_curl += 0.3 * w;
                s.twist += 25.0 * w;
                s.ruffle_freq = s.ruffle_freq.max(2.0);
                s.ruffle_amp += 0.06 * s.width * w;
                fade(&mut s.color);
                for c in [&mut s.color_base, &mut s.color_edge, &mut s.color_vein] {
                    c.iter_mut().for_each(fade);
                }
            });
            for whorl in &mut p.diagram.petal_whorls {
                whorl.tilt_angle = lerp(whorl.tilt_angle, 2.2, 0.5 * w);
            }
            fade(&mut p.stamen.color);
            fade(&mut p.stamen.anther_color);
            fade(&mut p.pistil.stigma_color);
            if let Some(t) = &mut p.tube {
                t.mouth_radius *= lerp(1.0, 0.7, w);
                fade(&mut t.color);
                fade(&mut t.color_throat);
                for c in [&mut t.color_star, &mut t.color_rim, &mut t.color_inside] {
                    c.iter_mut().for_each(fade);
                }
            }
        }
        p
    }

    /// Scale the tessellation of all organs. Used when a plant has many flowers.
    pub fn with_detail(&self, detail: f32) -> Self {
        let mut p = self.clone();
        let scale = |n: &mut u32, min: u32| *n = ((*n as f32 * detail).round() as u32).max(min);
        p.for_each_shape(|s| scale(&mut s.resolution, 3));
        scale(&mut p.receptacle.segments, 4);
        scale(&mut p.stamen.segments, 3);
        scale(&mut p.pistil.segments, 4);
        if detail < 0.35 {
            // Too small to count.
            if detail < 0.3 {
                p.diagram.pistil_whorls.clear();
            }
            let most = if detail < 0.3 { 3 } else { 5 };
            for whorl in &mut p.diagram.stamen_whorls {
                whorl.count = whorl.count.min(most);
            }
        }
        if let Some(t) = &mut p.tube {
            scale(&mut t.resolution, 4);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagram::Jitter;

    fn spread(params: &FlowerParams) -> f32 {
        let mesh = generate(params);
        mesh.positions
            .iter()
            .map(|p| p.x.hypot(p.z))
            .fold(0.0, f32::max)
    }

    #[test]
    fn default_flower_is_valid() {
        let mesh = generate(&FlowerParams::default());
        assert!(mesh.triangle_count() > 0);
        assert!(mesh.positions.iter().all(|p| p.is_finite()));
        assert!(mesh.normals.iter().all(|n| (n.length() - 1.0).abs() < 1e-3));
    }

    #[test]
    fn sepals_use_their_own_shape() {
        // The first version drew sepals with the petal mesh.
        let color = Vec3::new(0.1, 0.2, 0.3);
        let mut params = FlowerParams::default();
        params.diagram.jitter = Jitter::NONE;
        params.sepal.color = color;
        assert!(!generate(&params).colors.contains(&color));
        params.diagram.sepal_whorls.push(Whorl::default());
        assert!(generate(&params).colors.contains(&color));
    }

    #[test]
    fn whorl_shape_overrides_the_shared_petal() {
        let mut params = FlowerParams::default();
        let before = spread(&params);
        params.diagram.petal_whorls[0].shape = Some(PetalParams {
            length: 9.0,
            ..Default::default()
        });
        assert!(spread(&params) > 2.0 * before);
    }

    #[test]
    fn stages_open_gradually() {
        let mut params = FlowerParams::default();
        params.diagram.jitter = Jitter::NONE;
        let sizes: Vec<f32> = (0..=4)
            .map(|i| spread(&params.at_stage(i as f32 / 4.0, 0.0)))
            .collect();
        assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
    }

    #[test]
    fn detail_reduces_triangles() {
        let params = FlowerParams::default();
        let low = generate(&params.with_detail(0.4)).triangle_count();
        assert!(low < generate(&params).triangle_count() / 2);
    }

    #[test]
    fn buds_have_their_own_color() {
        let bud = Vec3::new(0.9, 0.9, 0.2);
        let flower = FlowerParams {
            color_bud: Some(bud),
            ..Default::default()
        };
        assert_eq!(flower.at_stage(0.0, 0.0).petal.color, bud);
        assert_eq!(flower.at_stage(1.0, 0.0).petal.color, flower.petal.color);
        assert_eq!(flower.at_stage(0.0, 0.0).sepal.color, {
            let plain = FlowerParams::default();
            plain.at_stage(0.0, 0.0).sepal.color
        });
    }

    #[test]
    fn empty_diagram_is_only_a_receptacle() {
        let params = FlowerParams {
            diagram: FloralDiagram::default(),
            ..Default::default()
        };
        assert!(!generate(&params).is_empty());
    }
}
