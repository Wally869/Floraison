//! Pistil: ovary, style and stigma.

use crate::stamen::spine_steps;
use floraison_core::{bent_spine, lerp, Bend, Mat4, Mesh, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PistilParams {
    /// Length from the receptacle to the stigma.
    pub length: f32,
    pub base_radius: f32,
    pub tip_radius: f32,
    /// Bend toward (+) or away from (-) the flower axis. 1 = half a turn.
    pub curl: f32,
    /// Radius of the ovary at the base. 0 = no visible ovary.
    pub ovary_radius: f32,
    pub ovary_length: f32,
    pub stigma_radius: f32,
    /// 0 or 1 = one round stigma. More = a ring of separate lobes.
    pub stigma_lobes: u32,
    pub segments: u32,
    pub color: Vec3,
    pub stigma_color: Vec3,
}

impl Default for PistilParams {
    fn default() -> Self {
        Self {
            length: 1.8,
            base_radius: 0.07,
            tip_radius: 0.05,
            curl: 0.0,
            ovary_radius: 0.0,
            ovary_length: 0.6,
            stigma_radius: 0.12,
            stigma_lobes: 1,
            segments: 8,
            color: Vec3::new(0.65, 0.78, 0.4),
            stigma_color: Vec3::new(0.85, 0.85, 0.45),
        }
    }
}

/// Generate a pistil that grows from the origin along +Y.
pub fn generate(params: &PistilParams) -> Mesh {
    let bend = Bend {
        curl: params.curl,
        ..Default::default()
    };
    let segments = params.segments.clamp(4, 24) as usize;
    let spine = bent_spine(params.length, &bend, spine_steps(&bend));
    let mut mesh = Mesh::tube(&spine, segments, params.color, |t| {
        lerp(params.base_radius, params.tip_radius, t)
    });

    if params.ovary_radius > 0.0 {
        let half = 0.5 * params.ovary_length;
        let radii = Vec3::new(params.ovary_radius, half, params.ovary_radius);
        let ovary = Mesh::ellipsoid(radii, segments, params.color);
        mesh.append_transformed(&ovary, &Mat4::from_translation(Vec3::Y * half * 0.9));
    }
    if params.stigma_radius > 0.0 {
        let tip = spine[spine.len() - 1].matrix(1.0);
        let r = params.stigma_radius;
        let stigma = Mesh::ellipsoid(Vec3::new(r, r * 0.8, r), segments, params.stigma_color);
        if params.stigma_lobes <= 1 {
            mesh.append_transformed(&stigma, &tip);
        } else {
            let lobes = params.stigma_lobes.min(16);
            // Ring radius that puts neighbor lobes in contact.
            let ring = (params.tip_radius + r * 0.8).max(r * lobes as f32 / TAU * 1.6);
            for i in 0..lobes {
                let (sin, cos) = (i as f32 / lobes as f32 * TAU).sin_cos();
                let offset = Mat4::from_translation(Vec3::new(cos * ring, 0.0, sin * ring));
                mesh.append_transformed(&stigma, &(tip * offset));
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_parts_add_geometry() {
        let count = |p: PistilParams| generate(&p).vertex_count();
        let plain = count(PistilParams::default());
        let ovary = count(PistilParams {
            ovary_radius: 0.3,
            ..Default::default()
        });
        let lobed = count(PistilParams {
            stigma_lobes: 3,
            ..Default::default()
        });
        assert!(ovary > plain && lobed > plain);
    }
}
