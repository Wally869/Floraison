//! Floral diagram: which organs a flower has and where they attach
//! (paper section 4.1).
//!
//! The diagram is a polar plot of the receptacle. Radius 0 is the apex and
//! radius 1 is the base rim, measured along the receptacle surface.

use crate::petal::PetalParams;
use floraison_core::curve::attach;
use floraison_core::{lerp, noise, Frame, Mat4, Profile, Vec3, GOLDEN_ANGLE};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// Upper limit for the "indefinite" fill.
const MAX_FILL: u32 = 1200;

/// Angular arrangement of the organs of a whorl.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Arrangement {
    /// Radial symmetry.
    EvenlySpaced,
    /// Golden angle between successive organs.
    GoldenSpiral,
    /// Fixed angle between successive organs, in radians.
    CustomOffset(f32),
}

/// A group of equal organs.
///
/// The `inner_*` fields describe the innermost organ. Between it and the
/// outermost one, values change linearly. Without them the whorl is a ring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Whorl {
    pub count: u32,
    /// Ignore `count` and fill the region with as many organs as fit, as the
    /// "indefinite" box of the paper does.
    pub indefinite: bool,
    /// Attachment radius on the diagram, 0 to 1.
    pub radius: f32,
    pub inner_radius: Option<f32>,
    pub pattern: Arrangement,
    /// Angle of the first organ, in radians.
    pub rotation_offset: f32,
    /// Angle of attachment, in radians. 0 = upright, PI/2 = horizontal.
    pub tilt_angle: f32,
    pub inner_tilt: Option<f32>,
    pub scale: f32,
    pub inner_scale: Option<f32>,
    /// Geometry for this whorl only. The paper lets the user associate any
    /// geometry with any element. Petals and sepals only.
    pub shape: Option<PetalParams>,
}

impl Default for Whorl {
    fn default() -> Self {
        Self {
            count: 5,
            indefinite: false,
            radius: 0.5,
            inner_radius: None,
            pattern: Arrangement::EvenlySpaced,
            rotation_offset: 0.0,
            tilt_angle: 0.0,
            inner_tilt: None,
            scale: 1.0,
            inner_scale: None,
            shape: None,
        }
    }
}

/// Random variation of the organ placement.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jitter {
    /// Offset along the receptacle, in diagram radius units.
    pub position: f32,
    /// Azimuth and tilt variation, in degrees.
    pub angle: f32,
    /// Relative size variation.
    pub size: f32,
    /// Shape variation of petals and sepals, 0 to 1.
    pub shape: f32,
    pub seed: u32,
}

impl Default for Jitter {
    fn default() -> Self {
        Self {
            position: 0.01,
            angle: 4.0,
            size: 0.06,
            shape: 0.4,
            seed: 42,
        }
    }
}

impl Jitter {
    /// No variation.
    pub const NONE: Jitter = Jitter {
        position: 0.0,
        angle: 0.0,
        size: 0.0,
        shape: 0.0,
        seed: 0,
    };
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloralDiagram {
    pub pistil_whorls: Vec<Whorl>,
    pub stamen_whorls: Vec<Whorl>,
    pub petal_whorls: Vec<Whorl>,
    pub sepal_whorls: Vec<Whorl>,
    pub jitter: Jitter,
}

impl Whorl {
    /// Attachment radius of the innermost organ.
    pub fn inner(&self) -> f32 {
        let default = if self.indefinite { 0.0 } else { self.radius };
        self.inner_radius.unwrap_or(default)
    }

    /// Number of organs on `profile`. `footprint` is the organ width at its
    /// attachment and is only used by an indefinite whorl.
    pub fn resolved_count(&self, profile: &Profile, footprint: f32) -> u32 {
        if !self.indefinite {
            return self.count;
        }
        let area = (profile.area_at(self.radius) - profile.area_at(self.inner())).abs();
        // 0.82 is the packing density of a golden spiral of discs.
        let organ = PI * 0.25 * (footprint * self.scale).max(1e-3).powi(2);
        ((0.82 * area / organ) as u32).clamp(1, MAX_FILL)
    }

    /// Transforms from organ space to flower space.
    ///
    /// Organs of a region get equal shares of its surface area. On a flat disc
    /// this is Vogel's spiral. On other receptacles it is the generalization by
    /// Prusinkiewicz et al. 2001, which the paper cites for its fill.
    pub fn placements(
        &self,
        profile: &Profile,
        footprint: f32,
        jitter: &Jitter,
        salt: u32,
    ) -> Vec<Mat4> {
        let count = self.resolved_count(profile, footprint);
        let inner = self.inner();
        let is_region = (self.radius - inner).abs() > 1e-4;
        let (inner_area, outer_area) = (profile.area_at(inner), profile.area_at(self.radius));
        let step = match self.pattern {
            Arrangement::EvenlySpaced => TAU / count.max(1) as f32,
            Arrangement::GoldenSpiral => GOLDEN_ANGLE,
            Arrangement::CustomOffset(offset) => offset,
        };
        let vary = |i: u32, channel: u32, amount: f32| {
            amount
                * noise(
                    jitter.seed ^ salt.wrapping_mul(0x9E37_79B9),
                    i * 4 + channel,
                )
        };

        (0..count)
            .map(|i| {
                // 0 at the innermost organ, 1 at the outermost.
                let t = if count > 1 {
                    i as f32 / (count - 1) as f32
                } else {
                    1.0
                };
                let mut radius = self.radius;
                if is_region {
                    let share = (i as f32 + 0.5) / count as f32;
                    radius = profile.radius_of_area(lerp(inner_area, outer_area, share));
                }
                radius += vary(i, 0, jitter.position);
                let wobble = jitter.angle.to_radians();
                let azimuth = self.rotation_offset + step * i as f32 + vary(i, 1, wobble);
                let tilt = lerp(
                    self.inner_tilt.unwrap_or(self.tilt_angle),
                    self.tilt_angle,
                    t,
                ) + vary(i, 2, wobble);
                let scale = lerp(self.inner_scale.unwrap_or(self.scale), self.scale, t)
                    * (1.0 + vary(i, 3, jitter.size)).max(0.1);

                let point = profile.at(radius);
                let (sin, cos) = azimuth.sin_cos();
                // Sink the base a little, so that no gap shows at the joint.
                let r = point.x * 0.92;
                let position = Vec3::new(r * cos, point.y, r * sin);
                let rotation = attach(azimuth, tilt);
                Frame { position, rotation }.matrix(scale)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::receptacle::ReceptacleParams;
    use floraison_core::Vec2;

    fn disc() -> Profile {
        Profile::new(vec![Vec2::ZERO, Vec2::new(1.0, 0.0)])
    }

    fn origins(whorl: &Whorl, profile: &Profile) -> Vec<Vec3> {
        whorl
            .placements(profile, 0.1, &Jitter::NONE, 0)
            .iter()
            .map(|m| m.transform_point3(Vec3::ZERO))
            .collect()
    }

    #[test]
    fn radius_moves_the_attachment() {
        // The first version ignored the diagram radius.
        let profile = ReceptacleParams::default().profile();
        let at = |radius| {
            origins(
                &Whorl {
                    radius,
                    ..Default::default()
                },
                &profile,
            )[0]
        };
        assert!(at(0.1).y > at(0.9).y + 0.2);
    }

    #[test]
    fn tilt_applies_to_every_organ() {
        let whorl = Whorl {
            tilt_angle: PI / 2.0,
            count: 1,
            ..Default::default()
        };
        let m = whorl.placements(&disc(), 0.1, &Jitter::NONE, 0)[0];
        assert!(m.transform_vector3(Vec3::Y).dot(Vec3::X) > 0.999);
    }

    #[test]
    fn region_has_uniform_density() {
        let whorl = Whorl {
            count: 400,
            radius: 1.0,
            inner_radius: Some(0.0),
            pattern: Arrangement::GoldenSpiral,
            ..Default::default()
        };
        let inside = origins(&whorl, &disc())
            .iter()
            .filter(|p| p.length() < 0.5 * 0.92)
            .count();
        // Half of the radius is a quarter of the area.
        assert!((90..=110).contains(&inside), "{inside}");
    }

    #[test]
    fn indefinite_fill_follows_the_footprint() {
        let whorl = Whorl {
            indefinite: true,
            radius: 1.0,
            ..Default::default()
        };
        let small = whorl.resolved_count(&disc(), 0.1);
        let large = whorl.resolved_count(&disc(), 0.2);
        assert!((small as f32 / large as f32 - 4.0).abs() < 0.1);
        assert_eq!(whorl.resolved_count(&disc(), 0.0), MAX_FILL);
    }

    #[test]
    fn jitter_is_repeatable() {
        let jitter = Jitter {
            position: 0.1,
            angle: 10.0,
            size: 0.2,
            shape: 0.0,
            seed: 7,
        };
        let whorl = Whorl::default();
        let a = whorl.placements(&disc(), 0.1, &jitter, 1);
        assert_eq!(a, whorl.placements(&disc(), 0.1, &jitter, 1));
        assert_ne!(a, whorl.placements(&disc(), 0.1, &jitter, 2));
        assert_ne!(a, whorl.placements(&disc(), 0.1, &Jitter::NONE, 1));
    }
}
