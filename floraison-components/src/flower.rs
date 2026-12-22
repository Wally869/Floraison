//! Complete flower: floral diagram plus organ geometry.

use crate::diagram::{FloralDiagram, Whorl};
use crate::petal::{self, PetalParams};
use crate::pistil::{self, PistilParams};
use crate::receptacle::{self, ReceptacleParams};
use crate::stamen::{self, StamenParams};
use crate::tube::{self, TubeParams};
use floraison_core::{lerp, Mat4, Mesh, Profile, Vec3};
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
        }
    }
}

/// Generate a flower with its base at the origin, facing +Y.
pub fn generate(params: &FlowerParams) -> Mesh {
    let mut mesh = receptacle::generate(&params.receptacle);
    let profile = params.receptacle.profile();
    let diagram = &params.diagram;

    let mut salt = 0;
    let mut place = |mesh: &mut Mesh, whorl: &Whorl, footprint: f32, organ: &Mesh| {
        let placements = whorl.placements(&profile, footprint, &diagram.jitter, salt);
        salt += 1;
        mesh.reserve_copies(organ, placements.len());
        for matrix in &placements {
            mesh.append_transformed(organ, matrix);
        }
    };

    if !diagram.pistil_whorls.is_empty() {
        let organ = pistil::generate(&params.pistil);
        let p = &params.pistil;
        let footprint = 2.0 * p.base_radius.max(p.ovary_radius).max(p.stigma_radius);
        for whorl in &diagram.pistil_whorls {
            place(&mut mesh, whorl, footprint, &organ);
        }
    }
    if !diagram.stamen_whorls.is_empty() {
        let organ = stamen::generate(&params.stamen);
        let footprint = params
            .stamen
            .anther_width
            .max(2.0 * params.stamen.filament_radius);
        for whorl in &diagram.stamen_whorls {
            place(&mut mesh, whorl, footprint, &organ);
        }
    }
    for (whorls, shared) in [
        (&diagram.petal_whorls, &params.petal),
        (&diagram.sepal_whorls, &params.sepal),
    ] {
        for whorl in whorls {
            let shape = whorl.shape.as_ref().unwrap_or(shared);
            place(&mut mesh, whorl, shape.base_width, &petal::generate(shape));
        }
    }
    if let Some(t) = &params.tube {
        let y = Profile::at(&profile, t.radius).y;
        mesh.append_transformed(&tube::generate(t), &Mat4::from_translation(Vec3::Y * y));
    }
    mesh
}

impl FlowerParams {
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
            p.for_each_shape(|s| {
                s.length *= lerp(0.45, 1.0, o);
                s.width *= lerp(0.6, 1.0, o);
                s.curl = lerp(0.3, s.curl, o);
                s.tip_curl *= o;
                s.cup = lerp(0.35, s.cup, o);
                s.lateral_curve *= o;
                s.ruffle_amp *= o;
                s.twist *= o;
                s.color = green.lerp(s.color, lerp(0.55, 1.0, o));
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
                t.color = green.lerp(t.color, lerp(0.5, 1.0, o));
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
            }
        }
        p
    }

    /// Scale the tessellation of all organs. Used when a plant has many flowers.
    pub fn with_detail(&self, detail: f32) -> Self {
        let mut p = self.clone();
        let scale = |n: &mut u32, min: u32| *n = ((*n as f32 * detail).round() as u32).max(min);
        p.for_each_shape(|s| scale(&mut s.resolution, 3));
        scale(&mut p.receptacle.segments, 6);
        scale(&mut p.stamen.segments, 3);
        scale(&mut p.pistil.segments, 4);
        if let Some(t) = &mut p.tube {
            scale(&mut t.resolution, 5);
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let params = FlowerParams::default();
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
    fn empty_diagram_is_only_a_receptacle() {
        let params = FlowerParams {
            diagram: FloralDiagram::default(),
            ..Default::default()
        };
        assert!(!generate(&params).is_empty());
    }
}
