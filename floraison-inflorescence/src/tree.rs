//! Trees by space colonization.
//!
//! Runions, Lane and Prusinkiewicz, "Modeling Trees with a Space Colonization
//! Algorithm", 2007. Points in the crown volume show free space. Each branch
//! node grows toward the points that are nearest to it. A point goes away when
//! a branch reaches it. Branches thus fill the crown and avoid each other.
//!
//! Each twig can carry a flower or a complete inflorescence.

use crate::layout::{grow, turn_to, Blade, Layout, Site, Stem, MAX_SITES};
use crate::InflorescenceParams;
use floraison_components::PetalParams;
use floraison_core::curve::attach;
use floraison_core::{lerp, noise, smoothstep, Frame, Polyline, Quat, Vec3, GOLDEN_ANGLE};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

const MAX_NODES: usize = 9000;

/// Outline of the crown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Crown {
    Round,
    /// Widest near the top, with a flat top.
    Umbrella,
    /// Widest near the base.
    Cone,
    Column,
    /// Narrow base, wide top.
    Vase,
}

impl Crown {
    /// Relative radius at the height `v` in the crown, 0 to 1.
    fn radius(self, v: f32) -> f32 {
        let round = |x: f32| (1.0 - x * x).max(0.0).sqrt();
        match self {
            Crown::Round => round(2.0 * v - 1.0),
            Crown::Umbrella => smoothstep(v / 0.55) * round(((v - 0.6) / 0.4).max(0.0)),
            Crown::Cone => (1.0 - v).powf(0.8) * smoothstep(v / 0.12),
            Crown::Column => 0.45 * round((2.0 * v - 1.0).powi(3)),
            Crown::Vase => (0.25 + 0.75 * v.powf(0.7)) * round(((v - 0.65) / 0.35).max(0.0)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TreeParams {
    pub crown: Crown,
    /// Total height.
    pub height: f32,
    /// Height of the lowest branches as a fraction of `height`.
    pub trunk: f32,
    pub crown_radius: f32,
    /// Number of trunks. More than one gives a shrub.
    pub stems: u32,
    /// Number of attraction points. More points give more branches.
    pub density: u32,
    /// Bends in the branches, 0 to 1.
    pub gnarl: f32,
    /// Branches grow up (+) or down (-).
    pub tropism: f32,
    /// Length of hanging shoots as a fraction of `height`.
    pub weeping: f32,
    /// Radius of the trunk at the ground.
    pub trunk_width: f32,
    pub twig_width: f32,
    pub bark_color: Vec3,

    /// Number of flowers or inflorescences.
    pub blossoms: u32,
    pub blossom_size: f32,
    /// Blossoms hang down (-1) or stand up (+1).
    pub blossom_tropism: f32,
    /// 0 = all buds, 1 = all open.
    pub bloom: f32,
    pub leaf_count: u32,
    pub leaf: PetalParams,
    /// Petals on the ground.
    pub fallen_petals: u32,
    pub seed: u32,
}

impl Default for TreeParams {
    fn default() -> Self {
        Self {
            crown: Crown::Round,
            height: 24.0,
            trunk: 0.25,
            crown_radius: 9.0,
            stems: 1,
            density: 700,
            gnarl: 0.35,
            tropism: 0.1,
            weeping: 0.0,
            trunk_width: 0.75,
            twig_width: 0.05,
            bark_color: Vec3::new(0.33, 0.25, 0.21),
            blossoms: 450,
            blossom_size: 0.4,
            blossom_tropism: 0.0,
            bloom: 0.85,
            leaf_count: 500,
            leaf: PetalParams {
                length: 1.3,
                width: 0.6,
                base_width: 0.12,
                widest: 0.45,
                tip_sharpness: 0.8,
                curl: -0.12,
                crease: 0.3,
                resolution: 4,
                color: Vec3::new(0.36, 0.55, 0.24),
                ..PetalParams::default()
            },
            fallen_petals: 120,
            seed: 1,
        }
    }
}

/// Random numbers with a running index.
struct Random {
    seed: u32,
    index: u32,
}

impl Random {
    /// In `[-1, 1)`.
    fn signed(&mut self) -> f32 {
        self.index += 1;
        noise(self.seed, self.index)
    }

    /// In `[0, 1)`.
    fn unit(&mut self) -> f32 {
        0.5 + 0.5 * self.signed()
    }

    fn vector(&mut self) -> Vec3 {
        Vec3::new(self.signed(), self.signed(), self.signed())
    }
}

#[derive(Clone, Copy)]
struct Node {
    position: Vec3,
    parent: Option<usize>,
}

/// Branch structure. A parent always has a lower index than its children.
pub(crate) struct Skeleton {
    nodes: Vec<Node>,
    radii: Vec<f32>,
}

impl TreeParams {
    fn random(&self, stream: u32) -> Random {
        Random {
            seed: self.seed.wrapping_mul(0x9E37_79B9) ^ stream,
            index: 0,
        }
    }

    fn attractors(&self) -> Vec<Vec3> {
        let mut random = self.random(1);
        let base = self.height * self.trunk.clamp(0.0, 0.9);
        let mut points = Vec::new();
        let wanted = self.density.clamp(20, 2500) as usize;
        for _ in 0..wanted * 30 {
            if points.len() == wanted {
                break;
            }
            let p = Vec3::new(random.signed(), random.unit(), random.signed());
            if p.x.hypot(p.z) <= self.crown.radius(p.y) {
                points.push(Vec3::new(
                    p.x * self.crown_radius,
                    lerp(base, self.height, p.y),
                    p.z * self.crown_radius,
                ));
            }
        }
        points
    }

    pub(crate) fn skeleton(&self) -> Skeleton {
        let mut random = self.random(2);
        let volume = self.height * (1.0 - self.trunk.clamp(0.0, 0.9)) * self.crown_radius.powi(2);
        // Mean distance between attraction points.
        let spacing = (2.0 * volume / self.density.max(20) as f32)
            .cbrt()
            .max(1e-3);
        let step = 0.45 * spacing;
        let (influence, kill) = (4.5 * spacing, 0.95 * spacing);

        let mut points = self.attractors();
        let mut nodes = self.trunks(&points, step, influence, &mut random);

        // Nearest node of each point. Updated only with the new nodes.
        let mut nearest = vec![(f32::MAX, 0usize); points.len()];
        let mut fresh = 0;
        for _ in 0..400 {
            for (point, best) in points.iter().zip(&mut nearest) {
                for (i, node) in nodes.iter().enumerate().skip(fresh) {
                    let d = node.position.distance_squared(*point);
                    if d < best.0 {
                        *best = (d, i);
                    }
                }
            }
            fresh = nodes.len();
            let keep: Vec<bool> = nearest.iter().map(|n| n.0 > kill * kill).collect();
            let mut it = keep.iter();
            points.retain(|_| *it.next().unwrap());
            let mut it = keep.iter();
            nearest.retain(|_| *it.next().unwrap());

            let mut pull = vec![Vec3::ZERO; nodes.len()];
            for (point, &(d, i)) in points.iter().zip(&nearest) {
                if d < influence * influence {
                    pull[i] += (*point - nodes[i].position).normalize_or_zero();
                }
            }
            for (i, pull) in pull.into_iter().enumerate() {
                if pull == Vec3::ZERO || nodes.len() >= MAX_NODES {
                    continue;
                }
                let bias = Vec3::Y * self.tropism + random.vector() * self.gnarl;
                let direction = (pull.normalize_or_zero() + bias).normalize_or(Vec3::Y);
                let position = nodes[i].position + direction * step;
                // A node between two points can try the same step again.
                let repeated = nodes[fresh.saturating_sub(400)..]
                    .iter()
                    .any(|n| n.parent == Some(i) && n.position.distance(position) < 0.5 * step);
                if !repeated {
                    nodes.push(Node {
                        position,
                        parent: Some(i),
                    });
                }
            }
            if nodes.len() == fresh || points.is_empty() {
                break;
            }
        }
        self.weep(&mut nodes, step, &mut random);
        smooth(&mut nodes);
        let radii = self.radii(&nodes);
        Skeleton { nodes, radii }
    }

    /// Trunks from the ground until the crown is in reach.
    fn trunks(&self, points: &[Vec3], step: f32, influence: f32, random: &mut Random) -> Vec<Node> {
        let mut nodes: Vec<Node> = Vec::new();
        let stems = self.stems.clamp(1, 9);
        let base = self.height * self.trunk.clamp(0.0, 0.9);
        for stem in 0..stems {
            let side = Quat::from_rotation_y(GOLDEN_ANGLE * stem as f32) * Vec3::X;
            let spread = if stems > 1 { 1.0 } else { 0.0 };
            let mut position = side * spread * self.trunk_width * 1.5;
            let mut heading = (Vec3::Y + side * spread * 0.45).normalize();
            let mut parent = None;
            loop {
                nodes.push(Node { position, parent });
                parent = Some(nodes.len() - 1);
                let near = points
                    .iter()
                    .any(|p| p.distance_squared(position) < (0.6 * influence).powi(2));
                if (near && position.y >= 0.8 * base) || position.y > self.height {
                    break;
                }
                heading = (heading + random.vector() * 0.35 * self.gnarl + Vec3::Y * 0.12)
                    .normalize_or(Vec3::Y);
                position += heading * step;
            }
        }
        nodes
    }

    /// Hanging shoots at the ends of the branches.
    fn weep(&self, nodes: &mut Vec<Node>, step: f32, random: &mut Random) {
        if self.weeping <= 0.0 {
            return;
        }
        let mut is_tip = vec![true; nodes.len()];
        for node in nodes.iter() {
            if let Some(parent) = node.parent {
                is_tip[parent] = false;
            }
        }
        for tip in 0..is_tip.len() {
            let Some(parent) = nodes[tip].parent.filter(|_| is_tip[tip]) else {
                continue;
            };
            let mut heading = (nodes[tip].position - nodes[parent].position).normalize_or(Vec3::Y);
            let length = self.weeping * self.height * (0.6 + 0.6 * random.unit());
            let (mut last, mut position) = (tip, nodes[tip].position);
            for _ in 0..(length / step) as usize {
                heading = turn_to(heading, Vec3::NEG_Y, 0.28);
                heading = (heading + random.vector() * 0.12 * self.gnarl).normalize();
                position += heading * step;
                if position.y < 0.04 * self.height || nodes.len() >= MAX_NODES {
                    break;
                }
                nodes.push(Node {
                    position,
                    parent: Some(last),
                });
                last = nodes.len() - 1;
            }
        }
    }

    /// Pipe model: the cross-section of a branch carries all its twigs.
    fn radii(&self, nodes: &[Node]) -> Vec<f32> {
        let mut twigs = vec![0.0f32; nodes.len()];
        for i in (0..nodes.len()).rev() {
            twigs[i] = twigs[i].max(1.0);
            if let Some(parent) = nodes[i].parent {
                twigs[parent] += twigs[i];
            }
        }
        // The exponent follows from the widths of the trunk and of a twig.
        let most = twigs.iter().copied().fold(1.0, f32::max).max(2.0);
        let ratio = (self.trunk_width / self.twig_width.max(1e-3)).max(1.01);
        let power = ratio.ln() / most.ln();
        twigs
            .iter()
            .map(|n| self.twig_width * n.powf(power))
            .collect()
    }
}

/// Smaller branch angles, as in the paper, and softer bends.
fn smooth(nodes: &mut [Node]) {
    let old: Vec<Vec3> = nodes.iter().map(|n| n.position).collect();
    for node in nodes.iter_mut() {
        if let Some(parent) = node.parent {
            node.position = node.position.lerp(old[parent], 0.4);
        }
    }
    for _ in 0..2 {
        let old: Vec<Vec3> = nodes.iter().map(|n| n.position).collect();
        let mut children = vec![(Vec3::ZERO, 0.0f32); nodes.len()];
        for node in nodes.iter() {
            if let Some(parent) = node.parent {
                children[parent].0 += node.position;
                children[parent].1 += 1.0;
            }
        }
        for (i, node) in nodes.iter_mut().enumerate() {
            if let (Some(parent), (sum, n)) = (node.parent, children[i]) {
                if n > 0.0 {
                    let mean = 0.5 * (old[parent] + sum / n);
                    node.position = old[i].lerp(mean, 0.5);
                }
            }
        }
    }
}

impl Skeleton {
    /// Tubes that follow the thickest child at each fork.
    fn stems(&self, tree: &TreeParams, out: &mut Vec<Stem>) {
        let count = self.nodes.len();
        let mut main = vec![None; count];
        for i in 0..count {
            if let Some(parent) = self.nodes[i].parent {
                let best: &mut Option<usize> = &mut main[parent];
                if best.is_none_or(|b| self.radii[i] > self.radii[b]) {
                    *best = Some(i);
                }
            }
        }
        for i in 0..count {
            let parent = self.nodes[i].parent;
            if parent.is_some_and(|p| main[p] == Some(i)) {
                continue;
            }
            // Start inside of the parent branch, so that no gap shows.
            let mut chain: Vec<(Vec3, f32)> = parent
                .map(|p| (self.nodes[p].position, self.radii[i]))
                .into_iter()
                .collect();
            if let (None, Some(child)) = (parent, main[i]) {
                // A leaning trunk goes into the ground, so that no side is open.
                let base = self.nodes[i].position;
                let into = (base - self.nodes[child].position).normalize_or(Vec3::NEG_Y);
                chain.push((base + into * tree.trunk_width, self.radii[i]));
            }
            let mut next = Some(i);
            while let Some(n) = next {
                chain.push((self.nodes[n].position, self.radii[n]));
                next = main[n];
            }
            if chain.len() < 2 {
                continue;
            }
            // Thin branches need fewer points.
            if self.radii[i] < 3.0 * tree.twig_width && chain.len() > 4 {
                let last = chain.len() - 1;
                let mut index = 0;
                chain.retain(|_| {
                    index += 1;
                    (index - 1) % 2 == 0 || index - 1 == last
                });
            }
            let points: Vec<Vec3> = chain.iter().map(|c| c.0).collect();
            let root = if parent.is_none() { 0.55 } else { 0.0 };
            out.push(Stem {
                frames: Polyline::from_points(&points).frames().to_vec(),
                radii: chain
                    .iter()
                    .map(|(p, r)| {
                        // Root flare.
                        let low = (1.0 - p.y / (3.0 * tree.trunk_width)).max(0.0);
                        r * (1.0 + root * low * low)
                    })
                    .collect(),
                color: tree.bark_color,
            });
        }
    }

    /// `count` random places on young wood, as `(position, branch, outward)`.
    fn places(
        &self,
        tree: &TreeParams,
        count: u32,
        random: &mut Random,
    ) -> Vec<(Vec3, Vec3, Vec3)> {
        let young: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.nodes[i].parent.is_some() && self.radii[i] < 3.2 * tree.twig_width)
            .collect();
        if young.is_empty() {
            return Vec::new();
        }
        let middle = Vec3::Y * tree.height * lerp(tree.trunk, 1.0, 0.35);
        (0..count)
            .map(|i| {
                // Even steps through the list spread them over the crown.
                let k = (i as f32 * 0.618_034 + 0.1 * random.unit()).fract();
                let node = young[(k * young.len() as f32) as usize % young.len()];
                let end = self.nodes[node].position;
                let start = self.nodes[self.nodes[node].parent.unwrap_or(node)].position;
                let position = start.lerp(end, random.unit());
                let outward = (position - middle).normalize_or(Vec3::Y);
                (position, (end - start).normalize_or(Vec3::Y), outward)
            })
            .collect()
    }
}

/// Structure of a tree. Each blossom is a flower, or `inflorescence`.
pub(crate) fn layout_tree<'a>(
    tree: &'a TreeParams,
    inflorescence: Option<&'a InflorescenceParams>,
) -> Layout<'a> {
    let mut out = Layout::default();
    let skeleton = tree.skeleton();
    skeleton.stems(tree, &mut out.stems);

    let mut random = tree.random(3);
    for (position, branch, outward) in skeleton.places(tree, tree.blossoms.min(3000), &mut random) {
        if out.sites.len() >= MAX_SITES {
            break;
        }
        let side = Frame::facing(position, branch).rotation
            * attach(TAU * random.unit(), 1.1 + 0.3 * random.signed())
            * Vec3::Y;
        let mut direction = (side + 0.8 * outward).normalize_or(Vec3::Y);
        let target = Vec3::Y * tree.blossom_tropism.signum();
        direction = turn_to(direction, target, tree.blossom_tropism.abs());
        let site = Site {
            frame: Frame::facing(position, direction),
            scale: tree.blossom_size * (1.0 + 0.2 * random.signed()),
            age: random.unit().sqrt(),
            stalk: None,
        };
        random.index += 1;
        match inflorescence {
            Some(params) => grow(params, site, params.seed ^ (random.index << 8), 1, &mut out),
            None => out.sites.push(site),
        }
    }

    let mut random = tree.random(4);
    for (position, branch, outward) in skeleton.places(tree, tree.leaf_count.min(6000), &mut random)
    {
        let side =
            Frame::facing(position, branch).rotation * attach(TAU * random.unit(), 0.9) * Vec3::Y;
        let direction = (side + 0.6 * outward).normalize_or(Vec3::Y);
        let frame = Frame::facing(position, direction);
        out.foliage.push(Blade {
            shape: &tree.leaf,
            matrix: frame.matrix(1.0 + 0.3 * random.signed()),
            variant: random.index,
        });
    }
    out
}

/// Petals that lie on the ground below the crown.
pub(crate) fn fallen_petals<'a>(tree: &TreeParams, petal: &'a PetalParams) -> Vec<Blade<'a>> {
    let mut random = tree.random(5);
    (0..tree.fallen_petals.min(2000))
        .map(|i| {
            let angle = TAU * random.unit();
            let distance = 1.25 * tree.crown_radius * random.unit().sqrt();
            let position = Vec3::new(distance * angle.cos(), 0.0, distance * angle.sin());
            // Horizontal, with the inner side up.
            let lying = attach(TAU * random.unit(), 1.5 + 0.12 * random.signed());
            let frame = Frame {
                position,
                rotation: lying,
            };
            Blade {
                shape: petal,
                matrix: frame.matrix(tree.blossom_size * 0.9),
                variant: i,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branches_fill_the_crown_and_stay_in_it() {
        for crown in [
            Crown::Round,
            Crown::Umbrella,
            Crown::Cone,
            Crown::Column,
            Crown::Vase,
        ] {
            let tree = TreeParams {
                crown,
                ..Default::default()
            };
            let s = tree.skeleton();
            assert!(s.nodes.len() > 200, "{crown:?}: {}", s.nodes.len());
            assert!(s.nodes.len() < MAX_NODES, "{crown:?}");
            for n in &s.nodes {
                assert!(n.position.is_finite());
                assert!(n.position.x.hypot(n.position.z) < 1.25 * tree.crown_radius);
                assert!(n.position.y < 1.15 * tree.height);
            }
        }
    }

    #[test]
    fn pipe_model_gives_the_wanted_widths() {
        let tree = TreeParams::default();
        let s = tree.skeleton();
        assert!((s.radii[0] - tree.trunk_width).abs() < 1e-3);
        let least = s.radii.iter().copied().fold(f32::MAX, f32::min);
        assert!((least - tree.twig_width).abs() < 1e-4);
        for (i, node) in s.nodes.iter().enumerate() {
            if let Some(parent) = node.parent {
                assert!(parent < i && s.radii[parent] >= s.radii[i]);
            }
        }
    }

    #[test]
    fn weeping_shoots_hang() {
        let tree = |weeping| TreeParams {
            weeping,
            trunk: 0.5,
            ..Default::default()
        };
        let lowest_tip = |t: &TreeParams| {
            let s = t.skeleton();
            s.nodes
                .iter()
                .filter(|n| n.position.x.hypot(n.position.z) > 0.5 * t.crown_radius)
                .map(|n| n.position.y)
                .fold(f32::MAX, f32::min)
        };
        assert!(lowest_tip(&tree(0.4)) < lowest_tip(&tree(0.0)) - 2.0);
    }

    #[test]
    fn same_seed_gives_the_same_tree() {
        let count = |seed| {
            let tree = TreeParams {
                seed,
                ..Default::default()
            };
            let s = tree.skeleton();
            s.nodes[s.nodes.len() - 1].position
        };
        assert_eq!(count(1), count(1));
        assert_ne!(count(1), count(2));
    }
}
