//! Room for each flower.
//!
//! 1. [`Bloom::make_room`]: flowers of an inflorescence bend their stalks until
//!    each one has room. A flower is a group of balls, so that flat flowers can
//!    stand side by side.
//! 2. [`Space`]: blossoms and leaves of a tree look for a free place.
//! 3. [`Bloom::confine`]: petals that still touch another flower bend back at a
//!    wall between the two flowers.

use crate::layout::{Layout, Site};
use floraison_components::{flower, FlowerParams};
use floraison_core::{lerp, smoothstep, Polyline, Quat, Vec3};
use std::collections::HashMap;
use std::ops::Range;

const STEPS: usize = 14;
/// Above this number, the pass is too slow.
const MAX_FLOWERS: usize = 2500;
/// Above this number, a flower is one ball.
const DENSE: usize = 800;
/// Largest movement of a flower as a fraction of its stalk length.
const REACH: f32 = 0.5;
const BALLS: usize = 9;

/// Size and rough shape of an open flower at scale 1.
#[derive(Debug, Clone)]
pub struct Bloom {
    /// Distance from the attachment to the center of the flower.
    pub height: f32,
    pub radius: f32,
    /// Farthest point from the center.
    reach: f32,
    balls: Vec<(Vec3, f32)>,
}

impl Bloom {
    pub fn measure(flower: &FlowerParams) -> Self {
        let mesh = flower::generate(&flower.with_detail(0.3));
        let points = &mesh.positions;
        let (mut low, mut high, mut radius) = (0.0f32, 0.0f32, 0.0f32);
        for p in points {
            low = low.min(p.y);
            high = high.max(p.y);
            radius = radius.max(p.x.hypot(p.z));
        }
        let half = 0.5 * (high - low);
        let height = 0.5 * (high + low);
        let center = Vec3::Y * height;

        // Points far from each other, starting with the center.
        let mut picked = vec![center];
        let mut nearest: Vec<f32> = points.iter().map(|p| p.distance(center)).collect();
        while picked.len() < BALLS {
            let far = (0..points.len()).max_by(|a, b| nearest[*a].total_cmp(&nearest[*b]));
            let Some(far) = far.filter(|f| nearest[*f] > 1e-3) else {
                break;
            };
            picked.push(points[far]);
            for (n, p) in nearest.iter_mut().zip(points) {
                *n = n.min(p.distance(points[far]));
            }
        }
        let balls = picked
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let gap = picked
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, q)| p.distance(*q))
                    .fold(2.0 * radius, f32::min);
                // The outer balls stay inside of the outline.
                let r = 0.45 * gap;
                (*p + (center - *p).normalize_or_zero() * (0.8 * r), r)
            })
            .collect();
        Self {
            height,
            // Flat flowers can stand closer than their diameter.
            radius: lerp(half.min(radius), half.max(radius), 0.6),
            reach: points
                .iter()
                .map(|p| p.distance(center))
                .fold(0.0, f32::max),
            balls,
        }
    }

    /// Buds are smaller.
    fn openness(site: &Site) -> f32 {
        (0.35 + 1.1 * site.age).min(1.0)
    }

    /// Center and radius in world space.
    pub(crate) fn sphere(&self, site: &Site) -> (Vec3, f32) {
        let center = site.frame.position + site.frame.direction() * self.height * site.scale;
        (center, self.radius * site.scale * Self::openness(site))
    }

    pub(crate) fn make_room(&self, layout: &mut Layout, strength: f32) {
        let count = layout.sites.len();
        if strength <= 0.0 || !(2..=MAX_FLOWERS).contains(&count) {
            return;
        }
        let (mut centers, radii): (Vec<_>, Vec<_>) =
            layout.sites.iter().map(|s| self.sphere(s)).unzip();
        let origins = centers.clone();
        // Balls relative to the center of each flower.
        let balls: Vec<Vec<(Vec3, f32)>> = layout
            .sites
            .iter()
            .zip(&centers)
            .map(|(site, center)| {
                let k = site.scale * Self::openness(site);
                if count > DENSE {
                    return vec![(Vec3::ZERO, 0.8 * self.radius * k)];
                }
                let ball = |(p, r): &(Vec3, f32)| (site.frame.point(*p * k) - *center, r * k);
                self.balls.iter().map(ball).collect()
            })
            .collect();
        let extent: Vec<f32> = layout
            .sites
            .iter()
            .map(|s| self.reach * s.scale * Self::openness(s))
            .collect();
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
        // Stalks as lines. They move with their flowers.
        let roots: Vec<Option<(Vec3, f32)>> = layout
            .sites
            .iter()
            .map(|s| {
                let stem = &layout.stems[s.stalk?];
                Some((stem.frames[0].position, stem.radii[0]))
            })
            .collect();
        let necks: Vec<Vec3> = layout
            .sites
            .iter()
            .zip(&origins)
            .map(|(s, o)| s.frame.position - *o)
            .collect();
        // Points on all stems that carry more than one flower.
        let largest = extent.iter().copied().fold(1e-3, f32::max);
        let mut carried = vec![false; layout.stems.len()];
        for i in layout.sites.iter().filter_map(|s| s.stalk) {
            carried[i] = true;
        }
        let mut axes = Space::new(largest);
        for (stem, _) in layout.stems.iter().zip(&carried).filter(|(_, c)| !**c) {
            for (pair, radius) in stem.frames.windows(2).zip(&stem.radii) {
                let (a, b) = (pair[0].position, pair[1].position);
                let parts = (a.distance(b) / (0.35 * largest)).ceil().clamp(1.0, 60.0);
                for k in 0..=parts as usize {
                    axes.add(a.lerp(b, k as f32 / parts), *radius);
                }
            }
        }

        let steps = if count > DENSE { STEPS / 2 } else { STEPS };
        let mut neighbors: Vec<(usize, usize)> = Vec::new();
        for step in 0..steps {
            if step % 4 == 0 {
                neighbors.clear();
                let mut space = Space::new(2.2 * largest);
                for (i, c) in centers.iter().enumerate() {
                    space.near(*c, |j| {
                        if centers[j].distance(*c) < 1.1 * (extent[i] + extent[j]) {
                            neighbors.push((j, i));
                        }
                    });
                    space.add(*c, 0.0);
                }
            }
            let mut push = vec![Vec3::ZERO; count];
            for &(i, j) in &neighbors {
                let apart = centers[i] - centers[j];
                let mut depth = 0.0f32;
                for (p, r) in &balls[i] {
                    for (q, s) in &balls[j] {
                        depth = depth.max(r + s - (apart + *p - *q).length());
                    }
                }
                let step = apart.normalize_or(Vec3::Y) * (0.3 * depth * strength);
                push[i] += step;
                push[j] -= step;
                // A flower also makes room for the stalk of its neighbor.
                for (a, b) in [(i, j), (j, i)] {
                    let Some((root, radius)) = roots[b] else {
                        continue;
                    };
                    let line = [root, centers[b] + necks[b]];
                    let apart = centers[a] - closest(&line, centers[a]);
                    let depth = 0.6 * radii[a] + radius - apart.length();
                    if depth > 0.0 {
                        let step = apart.normalize_or(Vec3::Y) * (0.25 * depth * strength);
                        push[a] += step;
                        push[b] -= step;
                    }
                }
            }
            for i in 0..count {
                let mut nearest = (0.0, Vec3::ZERO);
                axes.near(centers[i], |k| {
                    let (p, radius) = axes.balls[k];
                    let apart = centers[i] - p;
                    let depth = 0.6 * radii[i] + radius - apart.length();
                    if depth > nearest.0 {
                        nearest = (depth, apart);
                    }
                });
                push[i] += nearest.1.normalize_or_zero() * (0.5 * nearest.0 * strength);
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

    /// Keep each flower on its side of a wall between it and each neighbor.
    ///
    /// `ranges` holds the vertices of each site. The walls make a convex cell
    /// around each flower, so flowers in different cells cannot cross.
    pub(crate) fn confine(&self, positions: &mut [Vec3], ranges: &[Range<usize>], sites: &[Site]) {
        let spheres: Vec<(Vec3, f32)> = sites
            .iter()
            .map(|s| {
                let k = s.scale * Self::openness(s);
                (
                    s.frame.position + s.frame.direction() * self.height * k,
                    self.reach * k,
                )
            })
            .collect();
        let largest = spheres.iter().map(|s| s.1).fold(1e-4, f32::max);
        let mut space = Space::new(2.0 * largest);
        for (c, r) in &spheres {
            space.add(*c, *r);
        }
        for (i, range) in ranges.iter().enumerate() {
            let (center, r) = spheres[i];
            let mut walls = Vec::new();
            space.near(center, |j| {
                let (other, s) = spheres[j];
                let apart = other - center;
                let d = apart.length();
                if j == i || d > r + s || d < 0.05 * r {
                    return;
                }
                // The larger flower gets more room.
                let at = (0.5 * (d * d + r * r - s * s) / d).clamp(0.25 * d, 0.75 * d);
                walls.push((apart / d, at, (0.22 * r).min(0.5 * at)));
            });
            if walls.is_empty() {
                continue;
            }
            let base = sites[i].frame.position;
            for p in &mut positions[range.clone()] {
                // The attachment to the stalk does not move.
                let free = smoothstep(p.distance(base) / (0.45 * r).max(1e-6));
                for (normal, at, soft) in &walls {
                    let beyond = (*p - center).dot(*normal) - at;
                    if beyond > -soft {
                        let bent = -soft * (-(beyond + soft) / soft).exp();
                        *p += *normal * ((bent - beyond) * free);
                    }
                }
            }
        }
    }
}

/// Balls in a grid, to find the ones near a point.
pub(crate) struct Space {
    cell: f32,
    balls: Vec<(Vec3, f32)>,
    grid: HashMap<[i32; 3], Vec<usize>>,
}

impl Space {
    /// `cell` is the largest distance at which balls are found.
    pub fn new(cell: f32) -> Self {
        Self {
            cell: cell.max(1e-3),
            balls: Vec::new(),
            grid: HashMap::new(),
        }
    }

    fn key(&self, p: Vec3) -> [i32; 3] {
        (p / self.cell).floor().to_array().map(|c| c as i32)
    }

    pub fn add(&mut self, center: Vec3, radius: f32) {
        let key = self.key(center);
        self.grid.entry(key).or_default().push(self.balls.len());
        self.balls.push((center, radius));
    }

    /// Call `visit` with the index of each ball in the cells around `p`.
    pub fn near(&self, p: Vec3, mut visit: impl FnMut(usize)) {
        let [x, y, z] = self.key(p);
        for i in x - 1..=x + 1 {
            for j in y - 1..=y + 1 {
                for k in z - 1..=z + 1 {
                    if let Some(cell) = self.grid.get(&[i, j, k]) {
                        cell.iter().copied().for_each(&mut visit);
                    }
                }
            }
        }
    }

    /// True if a ball at `p` touches no stored ball. `scale` applies to the
    /// radius of the stored ones.
    pub fn is_free(&self, p: Vec3, radius: f32, scale: f32) -> bool {
        let mut free = true;
        self.near(p, |i| {
            let (q, r) = self.balls[i];
            free &= p.distance_squared(q) > (radius + scale * r).powi(2);
        });
        free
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
    use floraison_core::Frame;

    #[test]
    fn crowded_flowers_move_apart() {
        let params = InflorescenceParams {
            branch_count: 20,
            internode_bottom: 0.4,
            internode_top: 0.3,
            branch_length_bottom: 3.0,
            branch_length_top: 2.0,
            spacing: 1.0,
            ..Default::default()
        };
        let bloom = Bloom::measure(&FlowerParams::default());
        let overlap = |used: Option<&Bloom>| {
            let l = layout(&params, used);
            let balls: Vec<Vec<(Vec3, f32)>> = l
                .sites
                .iter()
                .map(|s| {
                    let k = s.scale * Bloom::openness(s);
                    let ball = |(p, r): &(Vec3, f32)| (s.frame.point(*p * k), r * k);
                    bloom.balls.iter().map(ball).collect()
                })
                .collect();
            let mut sum = 0.0;
            for (i, a) in balls.iter().enumerate() {
                for b in &balls[i + 1..] {
                    for (p, r) in a {
                        for (q, s) in b {
                            sum += (r + s - p.distance(*q)).max(0.0);
                        }
                    }
                }
            }
            sum
        };
        let (before, after) = (overlap(None), overlap(Some(&bloom)));
        assert!(after < 0.6 * before, "{before} -> {after}");
    }

    #[test]
    fn petals_stay_on_their_side() {
        let flower = FlowerParams::default();
        let bloom = Bloom::measure(&flower);
        let site = |x: f32| Site {
            frame: Frame {
                position: Vec3::X * x,
                ..Frame::IDENTITY
            },
            scale: 1.0,
            age: 1.0,
            stalk: None,
        };
        let sites = [site(0.0), site(1.4 * bloom.reach)];
        let part = flower::generate(&flower).positions;
        let mut points: Vec<Vec3> = part.clone();
        points.extend(part.iter().map(|p| *p + sites[1].frame.position));
        let n = part.len();
        bloom.confine(&mut points, &[0..n, n..2 * n], &sites);
        let wall = 0.7 * bloom.reach;
        assert!(part.iter().any(|p| p.x > wall));
        assert!(points[..n].iter().all(|p| p.x < wall));
        assert!(points[n..].iter().all(|p| p.x > wall));
    }
}
