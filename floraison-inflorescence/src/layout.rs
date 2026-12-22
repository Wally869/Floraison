//! Structure of an inflorescence, without any flower geometry.

use crate::{InflorescenceParams, Pattern};
use floraison_components::PetalParams;
use floraison_core::curve::attach;
use floraison_core::reconstruct::reconstruct;
use floraison_core::{bent_spine, lerp, Bend, Frame, Mat4, Polyline, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Upper limits against runaway parameter combinations.
const MAX_SITES: usize = 2500;
const MAX_NESTING: usize = 3;
const MAX_LEVELS: u32 = 7;

/// A stem segment with a radius at each end.
#[derive(Debug, Clone)]
pub struct Stem {
    pub frames: Vec<Frame>,
    pub radius: (f32, f32),
}

/// A place for one flower.
#[derive(Debug, Clone, Copy)]
pub struct Site {
    pub frame: Frame,
    pub scale: f32,
    /// 0 = youngest, 1 = oldest.
    pub age: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Layout<'a> {
    pub stems: Vec<Stem>,
    pub sites: Vec<Site>,
    /// Leaves and bracts.
    pub foliage: Vec<(&'a PetalParams, Mat4)>,
}

/// Compute the structure for `params`, with the stem base at the origin.
pub fn layout(params: &InflorescenceParams) -> Layout<'_> {
    let mut out = Layout::default();
    let root = Site {
        frame: Frame::IDENTITY,
        scale: 1.0,
        age: 1.0,
    };
    Builder {
        params,
        root,
        nesting: 0,
        out: &mut out,
    }
    .build();
    out
}

struct Builder<'a, 'o> {
    params: &'a InflorescenceParams,
    /// Where this inflorescence starts. `age` is that of the parent branch.
    root: Site,
    nesting: usize,
    out: &'o mut Layout<'a>,
}

impl Builder<'_, '_> {
    fn build(&mut self) {
        let p = self.params;
        match p.pattern {
            Pattern::Solitary => {
                let axis = self.axis(p.peduncle_length);
                let tip = axis.at(1.0);
                let frame = Frame::facing(tip.position, tip.direction());
                self.terminal(frame, 1.0, p.flower_size_top);
            }
            Pattern::Umbel => self.umbel(),
            Pattern::Raceme | Pattern::Spike | Pattern::Corymb => self.racemose(),
            Pattern::Dichasium | Pattern::Drepanium => {
                let axis = self.axis(p.peduncle_length);
                self.cyme(axis.at(1.0), 0);
            }
        }
    }

    /// Main axis in world space. Also emits its stem and its leaves.
    fn axis(&mut self, length: f32) -> Polyline {
        let p = self.params;
        let length = length.max(0.01);
        let local = if p.axis_stroke.len() >= 3 {
            let line = Polyline::from_points(&reconstruct(&p.axis_stroke, 32));
            let scale = length / line.length().max(1e-4);
            let origin = line.frames()[0].position;
            line.frames()
                .iter()
                .map(|f| Frame {
                    position: (f.position - origin) * scale,
                    ..*f
                })
                .collect()
        } else {
            let bend = Bend {
                // A plant bends in its upper part. Share the bend accordingly.
                curl: p.axis_bend * 0.3,
                tip_curl: p.axis_bend * 0.7,
                ..Default::default()
            };
            let steps = if p.axis_bend.abs() > 1e-3 { 20 } else { 1 };
            bent_spine(length, &bend, steps)
        };
        let frames: Vec<Frame> = local
            .iter()
            .map(|f| {
                self.root.frame.then(&Frame {
                    position: f.position * self.root.scale,
                    ..*f
                })
            })
            .collect();
        let axis = Polyline::from_frames(frames.clone());
        self.stem(frames, 1.0, 0.65);
        self.leaves(&axis);
        axis
    }

    fn stem(&mut self, frames: Vec<Frame>, base: f32, tip: f32) {
        let radius = self.params.stem_width * self.root.scale;
        self.out.stems.push(Stem {
            frames,
            radius: (radius * base, radius * tip),
        });
    }

    fn leaves(&mut self, axis: &Polyline) {
        let Some(leaves) = &self.params.leaves else {
            return;
        };
        let per_node = leaves.per_node.max(1);
        let last_node = (leaves.count.max(1) - 1) / per_node;
        for i in 0..leaves.count {
            let node = i / per_node;
            let t = node as f32 / last_node.max(1) as f32;
            let azimuth = leaves.rotation_angle.to_radians() * node as f32
                + TAU * (i % per_node) as f32 / per_node as f32;
            let mut frame = axis.at(lerp(leaves.start, leaves.end, t));
            frame.rotation *= attach(azimuth, leaves.angle.to_radians());
            let scale = lerp(1.0, leaves.top_scale, t) * self.root.scale;
            self.out.foliage.push((&leaves.shape, frame.matrix(scale)));
        }
    }

    /// Grow a stalk from `start` and return its end. `length` is not scaled.
    ///
    /// The stalk turns toward up or down as set by tropism and hardness.
    fn stalk(&mut self, start: Frame, length: f32, thickness: f32) -> Frame {
        let p = self.params;
        let length = length * self.root.scale;
        if length < 1e-4 {
            return Frame::facing(start.position, start.direction());
        }
        let direction = start.direction();
        let pull = (p.tropism * (1.0 - p.stem_hardness)).clamp(-1.0, 1.0);
        let target = Vec3::Y * pull.signum();
        let angle = direction.angle_between(target) * pull.abs();
        let pivot = direction.cross(target).normalize_or(Vec3::X);
        let steps = ((angle * 5.0).ceil() as usize).clamp(1, 10);

        let mut position = start.position;
        let mut points = vec![position];
        for i in 0..steps {
            let k = (i as f32 + 0.5) / steps as f32;
            let heading = Quat::from_axis_angle(pivot, angle * k * k) * direction;
            position += heading * (length / steps as f32);
            points.push(position);
        }
        let frames = Polyline::from_points(&points).frames().to_vec();
        self.stem(frames, thickness, thickness * 0.8);
        let end = Quat::from_axis_angle(pivot, angle) * direction;
        Frame::facing(position, end)
    }

    /// End of a branch: a flower, or the nested inflorescence.
    fn terminal(&mut self, frame: Frame, age: f32, size: f32) {
        if self.out.sites.len() >= MAX_SITES {
            return;
        }
        let site = Site {
            frame,
            scale: size.max(0.0) * self.root.scale,
            age: if self.nesting == 0 {
                age
            } else {
                0.6 * self.root.age + 0.4 * age
            },
        };
        match &self.params.sub {
            Some(sub) if self.nesting + 1 < MAX_NESTING => Builder {
                params: sub,
                root: site,
                nesting: self.nesting + 1,
                out: self.out,
            }
            .build(),
            _ => self.out.sites.push(site),
        }
    }

    fn bract(&mut self, base: &Frame, azimuth: f32, tilt: f32, size: f32) {
        if let Some(shape) = &self.params.bract {
            let frame = Frame {
                position: base.position,
                // Just below the branch that it carries.
                rotation: base.rotation * attach(azimuth, tilt + 0.25),
            };
            let matrix = frame.matrix(size * self.root.scale);
            self.out.foliage.push((shape, matrix));
        }
    }

    fn umbel(&mut self) {
        let p = self.params;
        let tip = self.axis(p.peduncle_length).at(1.0);
        let count = p.branch_count.max(1);
        let cos_center = p.angle_top.to_radians().cos();
        let cos_edge = p.angle_bottom.to_radians().cos();
        for i in 0..count {
            // 0 = center, 1 = edge. A uniform cosine covers the sphere evenly.
            let t = if count > 1 {
                i as f32 / (count - 1) as f32
            } else {
                0.0
            };
            let tilt = lerp(cos_center, cos_edge, t).clamp(-1.0, 1.0).acos();
            let azimuth = p.rotation_angle.to_radians() * i as f32;
            let size = lerp(p.flower_size_top, p.flower_size_bottom, t);
            self.bract(&tip, azimuth, tilt, size);
            let start = Frame {
                rotation: tip.rotation * attach(azimuth, tilt),
                ..tip
            };
            let length = lerp(p.branch_length_top, p.branch_length_bottom, t);
            let end = self.stalk(start, length, 0.45);
            // Indeterminate: the outer flowers open first.
            self.terminal(end, t, size);
        }
    }

    /// Raceme, spike and corymb. They differ only in the stalk length.
    fn racemose(&mut self) {
        let p = self.params;
        let per_node = p.branches_per_node.max(1);
        let nodes = p.branch_count.max(1).div_ceil(per_node);
        let along = |node: u32| node as f32 / (nodes.max(2) - 1) as f32;

        // Node heights from the internode lengths.
        let mut heights = vec![p.peduncle_length.max(0.0)];
        for node in 1..nodes {
            let gap = lerp(p.internode_bottom, p.internode_top, along(node - 1));
            heights.push(heights[heights.len() - 1] + gap.max(0.0));
        }
        let total = heights[heights.len() - 1].max(0.01);
        let axis = self.axis(total);

        let up = self.root.frame.direction();
        let top = axis.at(1.0).position + up * p.branch_length_top * self.root.scale;
        let surface = p.stem_width * self.root.scale;

        for i in 0..p.branch_count.max(1) {
            let node = i / per_node;
            let t = along(node);
            let base = axis.at(heights[node as usize] / total);
            let azimuth = p.rotation_angle.to_radians() * node as f32
                + TAU * (i % per_node) as f32 / per_node as f32;
            let tilt = lerp(p.angle_bottom, p.angle_top, t).to_radians();
            let size = lerp(p.flower_size_bottom, p.flower_size_top, t);
            self.bract(&base, azimuth, tilt, size);

            let rotation = base.rotation * attach(azimuth, tilt);
            let direction = rotation * Vec3::Y;
            let (offset, length) = match p.pattern {
                Pattern::Spike => (surface * 0.8, 0.0),
                Pattern::Corymb => {
                    let rise = (top - base.position).dot(up) / self.root.scale.max(1e-6);
                    (0.0, (rise / direction.dot(up).max(0.25)).max(0.0))
                }
                _ => (0.0, lerp(p.branch_length_bottom, p.branch_length_top, t)),
            };
            let start = Frame {
                position: base.position + direction * offset,
                rotation,
            };
            let end = self.stalk(start, length, 0.5);
            // Indeterminate: the lower flowers open first.
            self.terminal(end, 1.0 - t, size);
        }
    }

    /// Dichasium and drepanium: a terminal flower, then one or two branches
    /// with the parameters scaled by the child to parent ratios.
    fn cyme(&mut self, node: Frame, level: u32) {
        let p = self.params;
        let levels = p.recursion_depth.min(MAX_LEVELS);
        let power = level as i32;
        let thickness = 0.65 * 0.85f32.powi(power);

        // Determinate: the central flower opens first.
        let age = 1.0 - level as f32 / (levels + 1) as f32;
        let size = p.flower_size_bottom * p.size_ratio.powi(power);
        let head = self.stalk(node, p.head_length * p.head_ratio.powi(power), thickness);
        self.terminal(head, age, size);
        if level >= levels {
            return;
        }

        let tilt = (p.angle_bottom * p.angle_ratio.powi(power)).to_radians();
        let length = p.branch_length_bottom * p.length_ratio.powi(power);
        let sides = if p.pattern == Pattern::Dichasium {
            2
        } else {
            1
        };
        for side in 0..sides {
            // Azimuth -90 degrees continues the turn of the parent branch.
            let azimuth = p.rotation_angle.to_radians() - PI / 2.0 + PI * side as f32;
            self.bract(&node, azimuth, tilt, size);
            let start = Frame {
                rotation: node.rotation * attach(azimuth, tilt),
                ..node
            };
            let end = self.stalk(start, length, thickness);
            // Keep the roll of the branch, so that the turn stays in its plane.
            let bend = Quat::from_rotation_arc(start.direction(), end.direction());
            let next = Frame {
                position: end.position,
                rotation: (bend * start.rotation).normalize(),
            };
            self.cyme(next, level + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pattern: Pattern) -> InflorescenceParams {
        InflorescenceParams {
            pattern,
            ..Default::default()
        }
    }

    /// Flower sites of parameters that do not outlive the call.
    fn sites(params: InflorescenceParams) -> Vec<Site> {
        layout(&params).sites
    }

    #[test]
    fn site_counts() {
        for pattern in [
            Pattern::Raceme,
            Pattern::Spike,
            Pattern::Corymb,
            Pattern::Umbel,
        ] {
            assert_eq!(layout(&params(pattern)).sites.len(), 12, "{pattern:?}");
        }
        assert_eq!(layout(&params(Pattern::Solitary)).sites.len(), 1);
        // A full binary tree and a chain, 3 levels below the first flower.
        assert_eq!(layout(&params(Pattern::Dichasium)).sites.len(), 15);
        assert_eq!(layout(&params(Pattern::Drepanium)).sites.len(), 4);
    }

    #[test]
    fn down_angle_is_measured_from_the_axis() {
        // The first version measured it from the horizontal.
        let p = InflorescenceParams {
            angle_bottom: 10.0,
            angle_top: 80.0,
            ..params(Pattern::Raceme)
        };
        let l = layout(&p);
        let angle = |s: &Site| s.frame.direction().angle_between(Vec3::Y).to_degrees();
        assert!((angle(&l.sites[0]) - 10.0).abs() < 0.5);
        assert!((angle(&l.sites[11]) - 80.0).abs() < 0.5);
    }

    #[test]
    fn bloom_order_follows_the_pattern_type() {
        let raceme = sites(params(Pattern::Raceme));
        assert!(raceme[0].age > raceme[11].age);
        let umbel = sites(params(Pattern::Umbel));
        assert!(umbel[11].age > umbel[0].age, "outer first");
        let cyme = sites(params(Pattern::Dichasium));
        assert!(cyme[1..].iter().all(|s| s.age < cyme[0].age));
    }

    #[test]
    fn corymb_has_a_flat_top() {
        let l = sites(params(Pattern::Corymb));
        let heights: Vec<f32> = l.iter().map(|s| s.frame.position.y).collect();
        for h in &heights {
            assert!((h - heights[0]).abs() < 1e-3, "{heights:?}");
        }
    }

    #[test]
    fn dichasium_grows_up_and_leaves_its_first_plane() {
        // The first version grew sideways and stayed planar.
        let l = sites(InflorescenceParams {
            rotation_angle: 90.0,
            angle_bottom: 40.0,
            ..params(Pattern::Dichasium)
        });
        let base = InflorescenceParams::default().peduncle_length;
        assert!(l.iter().all(|s| s.frame.position.y > base));
        let range = |f: fn(&Vec3) -> f32| {
            l.iter()
                .map(|s| f(&s.frame.position).abs())
                .fold(0.0, f32::max)
        };
        assert!(range(|p| p.x) > 0.3 && range(|p| p.z) > 0.3);
    }

    #[test]
    fn drepanium_curls_in_one_plane() {
        let l = sites(InflorescenceParams {
            rotation_angle: 0.0,
            recursion_depth: 6,
            ..params(Pattern::Drepanium)
        });
        let flat = |f: fn(&Vec3) -> f32| l.iter().all(|s| f(&s.frame.position).abs() < 1e-3);
        assert!(flat(|p| p.x) || flat(|p| p.z));
    }

    #[test]
    fn compound_pattern_multiplies_sites() {
        let mut p = params(Pattern::Umbel);
        p.sub = Some(Box::new(InflorescenceParams {
            branch_count: 5,
            ..params(Pattern::Umbel)
        }));
        assert_eq!(layout(&p).sites.len(), 60);
    }

    #[test]
    fn tropism_turns_flowers_down_and_up() {
        for (tropism, sign) in [(-1.0, -1.0), (1.0, 1.0)] {
            let p = InflorescenceParams {
                tropism,
                ..params(Pattern::Raceme)
            };
            for s in layout(&p).sites {
                assert!((s.frame.direction().y - sign).abs() < 1e-2);
            }
        }
        let hard = InflorescenceParams {
            tropism: -1.0,
            stem_hardness: 1.0,
            ..params(Pattern::Raceme)
        };
        assert!(layout(&hard).sites[0].frame.direction().y > 0.0);
    }

    #[test]
    fn stroke_sets_the_shape_but_not_the_length() {
        let stroke = (0..20)
            .map(|i| {
                let y = i as f32;
                floraison_core::Vec2::new((y * 0.5).sin() * 3.0, y)
            })
            .collect();
        let p = InflorescenceParams {
            axis_stroke: stroke,
            peduncle_length: 7.0,
            ..params(Pattern::Solitary)
        };
        let l = layout(&p);
        let frames = &l.stems[0].frames;
        let length: f32 = frames
            .windows(2)
            .map(|w| w[0].position.distance(w[1].position))
            .sum();
        assert!((length - 7.0).abs() < 1e-2);
        assert!(frames.iter().any(|f| f.position.z.abs() > 0.1), "has depth");
    }

    #[test]
    fn site_limit_holds() {
        let mut p = params(Pattern::Raceme);
        p.branch_count = 200;
        p.sub = Some(Box::new(p.clone()));
        assert_eq!(layout(&p).sites.len(), MAX_SITES);
    }
}
