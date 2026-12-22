//! Layout to mesh.

use crate::{layout, InflorescenceParams};
use floraison_components::{flower, petal, FlowerParams, PetalParams};
use floraison_core::{lerp, smoothstep, Mesh};
use std::collections::HashMap;

/// Steps between a closed bud and an open flower, and up to full wilting.
const OPEN_STEPS: f32 = 6.0;
const WILT_STEPS: f32 = 3.0;

/// Generate the complete plant.
///
/// `stages` holds flower models in ascending order of age, as in the paper:
/// each one gets an equal share of the age range. With only one model, it is
/// the open flower and the younger stages come from [`FlowerParams::at_stage`].
pub fn assemble(params: &InflorescenceParams, stages: &[FlowerParams]) -> Mesh {
    assert!(!stages.is_empty(), "at least one flower model is necessary");
    let layout = layout(params);
    let mut mesh = Mesh::default();

    // Fewer triangles per flower when there are many flowers.
    let detail = (40.0 / layout.sites.len() as f32).powf(0.4).clamp(0.3, 1.0);
    let segments = if detail < 0.6 { 5 } else { 8 };

    for stem in &layout.stems {
        mesh.append(&Mesh::tube(
            &stem.frames,
            segments,
            params.stem_color,
            |t| lerp(stem.radius.0, stem.radius.1, t),
        ));
    }

    let mut shapes: HashMap<*const PetalParams, Mesh> = HashMap::new();
    for (shape, matrix) in &layout.foliage {
        let organ = shapes
            .entry(*shape)
            .or_insert_with(|| petal::generate(shape));
        mesh.append_transformed(organ, matrix);
    }

    let mut flowers: HashMap<(usize, u32, u32), Mesh> = HashMap::new();
    for site in &layout.sites {
        let (age, wilt) = distribute(site.age, params.age_distribution, params.wilting);
        let key = if stages.len() > 1 {
            let index = (age * stages.len() as f32) as usize;
            (index.min(stages.len() - 1), 0, 0)
        } else {
            let openness = smoothstep(age / 0.6);
            let wilt = (wilt * WILT_STEPS).round() as u32;
            (0, (openness * OPEN_STEPS).round() as u32, wilt)
        };
        let flower = flowers.entry(key).or_insert_with(|| {
            let model = stages[key.0].with_detail(detail);
            if stages.len() > 1 {
                flower::generate(&model)
            } else {
                let (open, wilt) = (key.1 as f32 / OPEN_STEPS, key.2 as f32 / WILT_STEPS);
                flower::generate(&model.at_stage(open, wilt))
            }
        });
        mesh.append_transformed(flower, &site.frame.matrix(site.scale));
    }
    mesh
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
    use floraison_core::Vec3;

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
            f
        };
        let params = InflorescenceParams::default();
        let mesh = assemble(&params, &[stage(young), stage(old)]);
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
            let mesh = assemble(&params, &[FlowerParams::default()]);
            assert!(mesh.triangle_count() > 0, "{pattern:?}");
            assert!(mesh.positions.iter().all(|p| p.is_finite()), "{pattern:?}");
        }
    }

    #[test]
    fn partial_json_uses_the_defaults() {
        let p: InflorescenceParams =
            serde_json::from_str(r#"{"pattern":"Umbel","sub":{"pattern":"Umbel"}}"#).unwrap();
        assert_eq!(p.branch_count, InflorescenceParams::default().branch_count);
        assert!(p.sub.is_some());
    }
}
