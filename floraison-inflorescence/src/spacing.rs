//! Flowers push each other apart.
//!
//! In a dense raceme, flowers touch and bend their stalks until each one has
//! room. Here each flower is a sphere at the end of an elastic stalk. Some
//! relaxation steps move the spheres, and each stalk bends to follow.

use crate::layout::{Layout, Site};
use floraison_core::{Polyline, Quat, Vec3};

const STEPS: usize = 14;
/// Above this number, flowers are small and the pass is slow.
const MAX_FLOWERS: usize = 800;
/// Largest movement of a flower as a fraction of its stalk length.
const REACH: f32 = 0.5;

/// Size of an open flower at scale 1.
#[derive(Debug, Clone, Copy)]
pub struct Bloom {
    /// Distance from the attachment to the center of the flower.
    pub height: f32,
    pub radius: f32,
}

impl Bloom {
    fn sphere(&self, site: &Site) -> (Vec3, f32) {
        // Buds are smaller.
        let open = (0.35 + 1.1 * site.age).min(1.0);
        let center = site.frame.position + site.frame.direction() * self.height * site.scale;
        (center, self.radius * site.scale * open)
    }

    pub(crate) fn make_room(&self, layout: &mut Layout, strength: f32) {
        let count = layout.sites.len();
        if strength <= 0.0 || !(2..=MAX_FLOWERS).contains(&count) {
            return;
        }
        let (mut centers, radii): (Vec<_>, Vec<_>) =
            layout.sites.iter().map(|s| self.sphere(s)).unzip();
        let origins = centers.clone();
        let reach: Vec<f32> = layout
            .sites
            .iter()
            .map(|s| {
                s.stalk.map_or(0.0, |i| {
                    let frames = &layout.stems[i].frames;
                    let ends = [0, frames.len() - 1].map(|k| frames[k].position);
                    REACH * ends[0].distance(ends[1])
                })
            })
            .collect();
        // The first stem is the main axis. Flowers must not enter it.
        let axis: Vec<Vec3> = layout.stems[0].frames.iter().map(|f| f.position).collect();

        for _ in 0..STEPS {
            let mut push = vec![Vec3::ZERO; count];
            for i in 0..count {
                for j in i + 1..count {
                    let apart = centers[i] - centers[j];
                    let wanted = (radii[i] + radii[j]) * strength;
                    let distance = apart.length();
                    if distance < wanted {
                        let away = apart.normalize_or(Vec3::Y);
                        let step = away * (0.3 * (wanted - distance));
                        push[i] += step;
                        push[j] -= step;
                    }
                }
                let nearest = closest(&axis, centers[i]);
                let apart = centers[i] - nearest;
                let wanted = 0.55 * radii[i] * strength;
                if apart.length() < wanted {
                    push[i] += apart.normalize_or_zero() * (0.5 * (wanted - apart.length()));
                }
            }
            for i in 0..count {
                let moved = centers[i] + push[i] - origins[i];
                centers[i] = origins[i] + moved.clamp_length_max(reach[i]);
            }
        }

        for (site, (center, origin)) in layout.sites.iter_mut().zip(centers.iter().zip(&origins)) {
            let offset = *center - *origin;
            let Some(stalk) = site.stalk.filter(|_| offset.length_squared() > 1e-10) else {
                continue;
            };
            let frames = &mut layout.stems[stalk].frames;
            let last = frames.len() - 1;
            let before = frames[last].direction();
            let points: Vec<Vec3> = frames
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let t = i as f32 / last as f32;
                    f.position + offset * (t * t * (1.5 - 0.5 * t))
                })
                .collect();
            *frames = Polyline::from_points(&points).frames().to_vec();
            let turn = Quat::from_rotation_arc(before, frames[last].direction());
            site.frame.position = points[last];
            site.frame.rotation = (turn * site.frame.rotation).normalize();
        }
    }
}

fn closest(line: &[Vec3], p: Vec3) -> Vec3 {
    line.windows(2)
        .map(|w| {
            let d = w[1] - w[0];
            let t = (p - w[0]).dot(d) / d.length_squared().max(1e-12);
            w[0] + d * t.clamp(0.0, 1.0)
        })
        .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        .unwrap_or(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout, InflorescenceParams};

    #[test]
    fn crowded_flowers_move_apart() {
        let params = InflorescenceParams {
            branch_count: 20,
            internode_bottom: 0.4,
            internode_top: 0.3,
            branch_length_bottom: 2.0,
            branch_length_top: 1.5,
            spacing: 1.0,
            ..Default::default()
        };
        let bloom = Bloom {
            height: 0.5,
            radius: 1.6,
        };
        let overlap = |bloom_used| {
            let l = layout(&params, bloom_used);
            let spheres: Vec<_> = l.sites.iter().map(|s| bloom.sphere(s)).collect();
            let mut sum = 0.0;
            for (i, a) in spheres.iter().enumerate() {
                for b in &spheres[i + 1..] {
                    sum += (a.1 + b.1 - a.0.distance(b.0)).max(0.0);
                }
            }
            sum
        };
        let (before, after) = (overlap(None), overlap(Some(bloom)));
        assert!(after < 0.6 * before, "{before} -> {after}");
    }
}
