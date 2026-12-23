//! Structure of an inflorescence, without any flower geometry.

use crate::foliage::avoid_flowers;
use crate::foliage::{Base, Clasp, Leaflets, Petiole};
use crate::spacing::Blooms;
use crate::{InflorescenceParams, Pattern, RingParams};
use floraison_components::PetalParams;
use floraison_core::curve::attach;
use floraison_core::reconstruct::reconstruct;
use floraison_core::{
    bent_spine, lerp, noise, smoothstep, Bend, Frame, Mat4, Mesh, Polyline, Quat, Surface, Vec3,
};
use std::f32::consts::{PI, TAU};

/// Upper limits against runaway parameter combinations.
pub(crate) const MAX_SITES: usize = 2500;
const MAX_NESTING: usize = 3;
const MAX_LEVELS: u32 = 7;

/// A stem segment with a radius at each frame.
#[derive(Debug, Clone)]
pub struct Stem {
    pub frames: Vec<Frame>,
    pub radii: Vec<f32>,
    pub color: Vec3,
    pub surface: Surface,
}

/// A place for one flower.
#[derive(Debug, Clone, Copy)]
pub struct Site<'a> {
    pub frame: Frame,
    pub scale: f32,
    /// 0 = youngest, 1 = oldest.
    pub age: f32,
    /// Index of the stalk that carries only this flower.
    pub stalk: Option<usize>,
    /// The ring that this flower is in.
    pub ring: Option<&'a RingParams>,
}

/// A leaf or a bract.
#[derive(Debug, Clone, Copy)]
pub struct Blade<'a> {
    pub shape: &'a PetalParams,
    pub matrix: Mat4,
    /// Selects one of some random variants of the shape.
    pub variant: u32,
    pub leaflets: Leaflets,
    pub base: Base,
    /// The place on the stem that a leaf can turn around to avoid flowers.
    pub node: Option<Clasp>,
}

#[derive(Debug, Clone, Default)]
pub struct Layout<'a> {
    pub stems: Vec<Stem>,
    pub sites: Vec<Site<'a>>,
    pub foliage: Vec<Blade<'a>>,
    /// Trunk and limbs of a tree.
    pub wood: Mesh,
}

/// Compute the structure for `params`, with the stem base at the origin.
///
/// `blooms` has the sizes of the flowers. With it, flowers make room for each
/// other.
pub fn layout<'a>(params: &'a InflorescenceParams, blooms: Option<&Blooms>) -> Layout<'a> {
    let mut out = Layout::default();
    let root = Site {
        frame: Frame::IDENTITY,
        scale: 1.0,
        age: 1.0,
        stalk: None,
        ring: None,
    };
    grow(params, root, params.seed, 0, &mut out);
    if let Some(blooms) = blooms {
        blooms.make_room(&mut out, params.spacing);
        if params.spacing > 0.0 {
            avoid_flowers(&mut out, blooms);
        }
    }
    out
}

/// Grow an inflorescence at `root` and add it to `out`.
pub(crate) fn grow<'a>(
    params: &'a InflorescenceParams,
    root: Site<'a>,
    seed: u32,
    nesting: usize,
    out: &mut Layout<'a>,
) {
    Builder {
        params,
        root,
        nesting,
        seed,
        draws: 0,
        share: 1.0,
        out,
    }
    .build();
}

struct Builder<'a, 'o> {
    params: &'a InflorescenceParams,
    /// Where this inflorescence starts. `age` is that of the parent branch.
    root: Site<'a>,
    nesting: usize,
    seed: u32,
    /// Number of random values used.
    draws: u32,
    /// Part of the branches that this inflorescence gets.
    share: f32,
    out: &'o mut Layout<'a>,
}

/// End of a stalk, and the stem that it is.
#[derive(Clone, Copy)]
struct Tip {
    frame: Frame,
    stalk: Option<usize>,
}

impl<'a> Builder<'a, '_> {
    fn build(&mut self) {
        let p = self.params;
        let (axis, first) = match p.pattern {
            Pattern::Solitary => {
                let axis = self.axis(p.peduncle_length);
                let tip = axis.at(1.0);
                let frame = Frame::facing(tip.position, tip.direction());
                self.terminal(Tip { frame, stalk: None }, 1.0, p.flower_size_top, 1.0);
                (axis, 0.0)
            }
            Pattern::Umbel => self.umbel(),
            Pattern::Raceme | Pattern::Spike | Pattern::Corymb => self.racemose(),
            Pattern::Dichasium | Pattern::Drepanium => {
                let axis = self.axis(p.peduncle_length);
                self.cyme(axis.at(1.0), 0);
                (axis, 1.0)
            }
        };
        for (i, ring) in p.rings.iter().enumerate() {
            self.ring(ring, i as u32, &axis, first);
        }
    }

    fn count(&self) -> u32 {
        ((self.params.branch_count as f32 * self.share).round() as u32).max(1)
    }

    /// Random value in `[-range, range]`, scaled by the irregularity.
    fn vary(&mut self, range: f32) -> f32 {
        self.draws += 1;
        noise(self.seed, self.draws) * range * self.params.irregularity
    }

    /// Slow random change along the axis and around it, in `[-range, range]`,
    /// scaled by the irregularity. Neighbors get nearly the same value, so the
    /// outline of the plant changes. Independent values would cancel out.
    fn trend(&self, kind: u32, t: f32, azimuth: f32, range: f32) -> f32 {
        let random = |i: u32| noise(self.seed ^ 0x5bd1_e995, 8 * kind + i);
        let along = (TAU * (0.8 + 0.5 * random(0)) * t + PI * random(1)).sin();
        let short = (TAU * (2.3 + 0.6 * random(2)) * t + PI * random(3)).sin();
        // One side has more light.
        let around = (azimuth - PI * random(4)).cos();
        (0.4 * along + 0.25 * short + 0.35 * around) * range * self.params.irregularity
    }

    /// Some branches never develop. `t` is 0 or 1 at the ends of the axis.
    fn is_missing(&mut self, count: u32, t: f32) -> bool {
        let chance = 0.3 * self.params.irregularity;
        self.draws += 1;
        let draw = 0.5 + 0.5 * noise(self.seed, self.draws);
        count >= 10 && (0.04..0.96).contains(&t) && draw < chance
    }

    /// Main axis in world space. Also emits its stem and its leaves.
    fn axis(&mut self, length: f32) -> Polyline {
        let p = self.params;
        let length = length.max(0.01);
        let local = if p.axis_stroke.len() >= 3 {
            let line = Polyline::from_points(&reconstruct(&p.axis_stroke, 48, p.axis_depth));
            let scale = length / line.length().max(1e-4);
            let origin = line.frames()[0].position;
            let turn = Quat::from_rotation_y(p.axis_angle.to_radians());
            line.frames()
                .iter()
                .map(|f| Frame {
                    position: turn * (f.position - origin) * scale,
                    // Turn the plane only, not the places of the branches.
                    rotation: (turn * f.rotation * turn.inverse()).normalize(),
                })
                .collect()
        } else {
            let bend = Bend {
                // A plant bends in its upper part. Share the bend accordingly.
                curl: p.axis_bend * 0.3,
                tip_curl: p.axis_bend * 0.7,
                ..Default::default()
            };
            let straight = p.axis_bend.abs() < 1e-3 && p.irregularity <= 0.0;
            let steps = match (straight, self.nesting) {
                (true, _) => 1,
                (_, 0) => 24,
                _ => 6,
            };
            self.wander(bent_spine(length, &bend, steps))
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
        let radius = p.stem_width * self.root.scale;
        let last = (frames.len() - 1) as f32;
        let radii = (0..frames.len())
            .map(|i| radius * lerp(1.0, 0.6, i as f32 / last))
            .collect();
        self.out.stems.push(Stem {
            frames,
            radii,
            color: p.stem_color,
            surface: Surface::Stem,
        });
        self.leaves(&axis);
        axis
    }

    /// Add slow random bends. No stem in nature is a ruler.
    fn wander(&mut self, mut frames: Vec<Frame>) -> Vec<Frame> {
        let bends: [f32; 6] =
            std::array::from_fn(|i| self.vary(0.62 / (1.0 + 0.7 * (i / 2) as f32)));
        let last = (frames.len() - 1) as f32;
        let turn = |t: f32| {
            let wave = |k: usize| {
                (0..3)
                    .map(|i| bends[k + 2 * i] * (PI * (i as f32 + 0.5) * t).sin())
                    .sum::<f32>()
            };
            Quat::from_rotation_x(wave(0)) * Quat::from_rotation_z(wave(1))
        };
        let steps: Vec<Vec3> = frames
            .windows(2)
            .map(|w| w[1].position - w[0].position)
            .collect();
        for (i, step) in steps.into_iter().enumerate() {
            frames[i + 1].position = frames[i].position + turn((i as f32 + 0.5) / last) * step;
        }
        for (i, frame) in frames.iter_mut().enumerate() {
            frame.rotation = (turn(i as f32 / last) * frame.rotation).normalize();
        }
        frames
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
                + TAU * (i % per_node) as f32 / per_node as f32
                + self.vary(0.4);
            let step = (leaves.end - leaves.start) / last_node.max(1) as f32;
            let place = lerp(leaves.start, leaves.end, t) + self.vary(0.5) * step;
            let place = place.clamp(0.0, 1.0);
            let mut frame = axis.at(place);
            let radius = self.params.stem_width * self.root.scale * lerp(1.0, 0.6, place);
            let clasp = Clasp {
                center: frame.position,
                axis: frame.direction(),
                radius,
            };
            let tilt = leaves.angle.to_radians() * (1.0 + self.vary(0.55));
            frame.rotation *= attach(azimuth, tilt);
            let size = 1.0 + self.vary(0.45);
            // The leaf starts at the surface of the stem.
            let out = frame.rotation * (Vec3::Y - Vec3::Z);
            let out = (out - clasp.axis * out.dot(clasp.axis)).normalize_or_zero();
            frame.position += out * radius;
            let scale = lerp(1.0, leaves.top_scale, t) * self.root.scale * size;
            let (width, color) = (self.params.stem_width, self.params.stem_color);
            self.out.foliage.push(Blade {
                shape: &leaves.shape,
                matrix: frame.matrix(scale),
                variant: i,
                leaflets: Leaflets::new(leaves.leaflets, leaves.leaflet_fan),
                base: if leaves.petiole > 0.0 {
                    Base::Stalk(Petiole::new(&leaves.shape, leaves.petiole, width, color))
                } else {
                    Base::Clasp(clasp, 2.4 * width)
                },
                node: Some(clasp),
            });
        }
    }

    /// Points of a stalk in world space, and its direction at the end.
    ///
    /// The stalk leaves the axis `along` its direction and turns to that of
    /// `start`. It then sags, wanders and follows light or gravity.
    fn stalk_path(
        &self,
        start: Frame,
        along: Vec3,
        length: f32,
        radius: f32,
        wander: [Vec3; 2],
    ) -> (Vec<Vec3>, Vec3) {
        let p = self.params;
        let soft = 1.0 - p.stem_hardness.clamp(0.0, 1.0);
        let direction = start.direction();
        // A cantilever: the bend grows with the length to width ratio.
        let slender = length / (2.0 * radius).max(1e-5);
        let sag = 1.5 * p.sag * soft * (1.0 - (-(slender / 55.0).powi(2)).exp());
        let pull = (p.tropism * soft).clamp(-1.0, 1.0);
        let supple = (slender / 14.0).min(1.0);

        let heading = |t: f32| {
            let mut d = direction;
            d = turn_to(
                d,
                along,
                0.45 * soft * supple * (1.0 - smoothstep(t / 0.45)),
            );
            // Only the horizontal part of the weight bends the stalk.
            let level = (1.0 - d.y * d.y).max(0.0).sqrt();
            let droop = sag * level * t * (1.4 - 0.4 * t);
            let angle = d.angle_between(Vec3::NEG_Y).max(1e-3);
            d = turn_to(d, Vec3::NEG_Y, droop / angle);
            d = (d + supple * (wander[0] * (PI * t).sin() + wander[1] * t)).normalize_or(d);
            turn_to(d, Vec3::Y * pull.signum(), pull.abs() * t * t)
        };
        let steps = if self.nesting > 0 { 4 } else { 16 };
        let mut position = start.position;
        let mut points = vec![position];
        for i in 0..steps {
            position += heading((i as f32 + 0.5) / steps as f32) * (length / steps as f32);
            points.push(position);
        }
        (points, heading(1.0))
    }

    /// Grow a stalk from `start`. `length` is not scaled.
    fn stalk(&mut self, start: Frame, along: Vec3, length: f32, thickness: f32) -> Tip {
        let length = length * self.root.scale;
        // A stalk without length uses its random numbers too. If not, all the
        // branches after it would change.
        let wander = self.stalk_wander();
        if length < 1e-4 {
            return Tip {
                frame: Frame::facing(start.position, start.direction()),
                stalk: None,
            };
        }
        let radius = self.stalk_radius(length, thickness);
        let (points, end) = self.stalk_path(start, along, length, radius, wander);
        self.emit_stalk(&points, end, radius)
    }

    fn stalk_wander(&mut self) -> [Vec3; 2] {
        std::array::from_fn(|_| Vec3::from_array(std::array::from_fn(|_| self.vary(0.4))))
    }

    /// Long stalks are thicker, or they could not carry a flower.
    fn stalk_radius(&self, length: f32, thickness: f32) -> f32 {
        let radius = self.params.stem_width * self.root.scale * thickness;
        radius * (length / (90.0 * radius).max(1e-5)).max(1.0).sqrt()
    }

    fn emit_stalk(&mut self, points: &[Vec3], end: Vec3, radius: f32) -> Tip {
        let frames = Polyline::from_points(points).frames().to_vec();
        let last = (frames.len() - 1) as f32;
        let radii = (0..frames.len())
            .map(|i| {
                let t = i as f32 / last;
                // Swollen at the joint and below the flower.
                let joint = 0.7 * (1.0 - t / 0.15).max(0.0) + 0.45 * ((t - 0.85) / 0.15).max(0.0);
                radius * lerp(1.0, 0.75, t) * (1.0 + joint)
            })
            .collect();
        self.out.stems.push(Stem {
            frames,
            radii,
            color: self.params.stem_color,
            surface: Surface::Stem,
        });
        Tip {
            frame: Frame::facing(points[points.len() - 1], end),
            stalk: Some(self.out.stems.len() - 1),
        }
    }

    /// End of a branch: a flower, or the nested inflorescence.
    ///
    /// `share` is the part of the branches that a nested one gets.
    fn terminal(&mut self, tip: Tip, age: f32, size: f32, share: f32) {
        if self.out.sites.len() >= MAX_SITES {
            return;
        }
        let age = (age + self.vary(0.25)).clamp(0.0, 1.0);
        let size = size * (1.0 + self.vary(0.2));
        let mut frame = tip.frame;
        // A flower does not look exactly along its stalk.
        let nod = [self.vary(0.45), self.vary(0.45)];
        frame.rotation =
            (frame.rotation * Quat::from_rotation_x(nod[0]) * Quat::from_rotation_z(nod[1]))
                .normalize();
        let site = Site {
            frame,
            scale: size.max(0.0) * self.root.scale,
            age: if self.nesting == 0 {
                age
            } else {
                0.6 * self.root.age + 0.4 * age
            },
            stalk: tip.stalk,
            ring: None,
        };
        match &self.params.sub {
            Some(sub) if self.nesting + 1 < MAX_NESTING => {
                self.draws += 1;
                Builder {
                    params: sub,
                    root: site,
                    nesting: self.nesting + 1,
                    seed: (noise(self.seed ^ sub.seed, self.draws) * 1e9) as i32 as u32,
                    draws: 0,
                    share,
                    out: self.out,
                }
                .build()
            }
            _ => self.out.sites.push(site),
        }
    }

    /// `radius` is that of the stem at `base`. 0 = the end of a stem.
    fn bract(&mut self, base: &Frame, azimuth: f32, tilt: f32, size: f32, radius: f32) {
        if let Some(shape) = &self.params.bract {
            // Just below the branch that it carries.
            let rotation = base.rotation * attach(azimuth, tilt + 0.25);
            let axis = base.direction();
            let out = rotation * (Vec3::Y - Vec3::Z);
            let out = (out - axis * out.dot(axis)).normalize_or_zero();
            let frame = Frame {
                position: base.position + out * radius,
                rotation,
            };
            self.draws += 1;
            self.out.foliage.push(Blade {
                shape,
                matrix: frame.matrix(size * self.root.scale),
                variant: self.draws,
                leaflets: Leaflets::default(),
                base: if radius > 0.0 {
                    let clasp = Clasp {
                        center: base.position,
                        axis: base.direction(),
                        radius,
                    };
                    Base::Clasp(clasp, f32::INFINITY)
                } else {
                    Base::Free
                },
                node: None,
            });
        }
    }

    /// Returns the axis and where the first branch is on it.
    fn umbel(&mut self) -> (Polyline, f32) {
        let p = self.params;
        let axis = self.axis(p.peduncle_length);
        let tip = axis.at(1.0);
        let count = self.count();
        let cos_center = p.angle_top.to_radians().cos();
        let cos_edge = p.angle_bottom.to_radians().cos();
        // Angle between neighbors, so that the variation has the correct size.
        let gap = (2.0 * TAU * (cos_center - cos_edge).abs() / count as f32).sqrt();
        // Many stalks are thin, or they would not fit.
        let thickness = 0.45 * (16.0 / count as f32).min(1.0).powf(0.35);
        let width = 2.0 * 1.7 * thickness * p.stem_width;
        let area = TAU * (cos_center - cos_edge).abs().max(0.05);
        // A few stalks fit on the end of the stem.
        let hub = if count > 8 {
            (0.7 * count as f32 * width * width / area).sqrt()
        } else {
            0.0
        };
        // It is lower where the branches are short, so that they stay outside.
        let hub = |t: f32| hub.min(0.3 * lerp(p.branch_length_top, p.branch_length_bottom, t));
        if hub(0.0).max(hub(1.0)) > p.stem_width {
            let radii = Vec3::new(hub(1.0), 0.85 * hub(0.0), hub(1.0)) * self.root.scale;
            let place = Mat4::from_rotation_translation(tip.rotation, tip.position);
            let dome = Mesh::ellipsoid(radii, 8, p.stem_color).made_of(Surface::Stem);
            self.out.wood.append_transformed(&dome, &place);
        }
        for i in 0..count {
            // 0 = center, 1 = edge. A uniform cosine covers the sphere evenly.
            let t = if count > 1 {
                i as f32 / (count - 1) as f32
            } else {
                0.0
            };
            let tilt = lerp(cos_center, cos_edge, t).clamp(-1.0, 1.0).acos();
            let azimuth = p.rotation_angle.to_radians() * i as f32
                + self.vary(0.6) * gap / tilt.sin().max(0.2);
            let tilt = tilt + self.vary(0.6) * gap;
            if self.is_missing(count, t) {
                continue;
            }
            let hub = hub(t);
            let size = lerp(p.flower_size_top, p.flower_size_bottom, t);
            self.bract(&tip, azimuth, tilt, size, hub * self.root.scale);
            let rotation = tip.rotation * attach(azimuth, tilt);
            // The stalks stand side by side on a small dome.
            let start = Frame {
                position: tip.position + rotation * Vec3::Y * (hub * self.root.scale),
                rotation,
            };
            let length = lerp(p.branch_length_top, p.branch_length_bottom, t);
            let slow = self.trend(0, tilt / PI, azimuth, 0.5);
            let length = (length * (1.0 + slow + self.vary(0.3)) - hub).max(0.0);
            let end = self.stalk(start, tip.direction(), length, thickness);
            // Indeterminate: the outer flowers open first.
            let late = self.trend(1, tilt / PI, azimuth, 0.3);
            self.terminal(end, t + late, size, lerp(p.sub_count_top, 1.0, t));
        }
        (axis, 1.0)
    }

    /// Raceme, spike and corymb. They differ only in the stalks.
    ///
    /// Returns the axis and where the first branch is on it.
    fn racemose(&mut self) -> (Polyline, f32) {
        let p = self.params;
        let count = self.count();
        let per_node = p.branches_per_node.max(1);
        let nodes = count.div_ceil(per_node);
        let along = |node: u32| node as f32 / (nodes.max(2) - 1) as f32;

        // Node heights from the internode lengths.
        let mut heights = vec![p.peduncle_length.max(0.0)];
        for node in 1..nodes {
            let gap = lerp(p.internode_bottom, p.internode_top, along(node - 1));
            let gap = gap * (1.0 + self.vary(0.6));
            heights.push(heights[heights.len() - 1] + gap.max(0.0));
        }
        let total = heights[heights.len() - 1].max(0.01);
        let axis = self.axis(total);

        let surface = p.stem_width * self.root.scale;

        for i in 0..count {
            let node = i / per_node;
            let t = along(node);
            if self.is_missing(count, t) {
                continue;
            }
            // The branches of a node are not at exactly the same height.
            let gap = lerp(p.internode_bottom, p.internode_top, t);
            let uneven = if per_node > 1 {
                self.vary(0.9) * gap
            } else {
                0.0
            };
            let base = axis.at(((heights[node as usize] + uneven) / total).clamp(0.0, 1.0));
            let azimuth = p.rotation_angle.to_radians() * node as f32
                + TAU * (i % per_node) as f32 / per_node as f32
                + self.vary(0.5);
            let azimuth = to_one_side(azimuth, p.one_sided);
            let tilt = lerp(p.angle_bottom, p.angle_top, t).to_radians();
            let slow = self.trend(2, t, azimuth, 0.5);
            let tilt = tilt * (1.0 + slow + self.vary(0.45));
            let size = lerp(p.flower_size_bottom, p.flower_size_top, t);
            let grown = 1.0 + self.trend(0, t, azimuth, 0.9);
            let late = self.trend(1, t, azimuth, 0.5);
            self.bract(&base, azimuth, tilt, size, surface * lerp(1.0, 0.6, t));

            let rotation = base.rotation * attach(azimuth, tilt);
            let direction = rotation * Vec3::Y;
            let mut start = Frame {
                position: base.position,
                rotation,
            };
            let end = match p.pattern {
                Pattern::Spike => {
                    start.position += direction * surface * 0.8;
                    self.stalk(start, base.direction(), 0.0, 0.5)
                }
                Pattern::Corymb => {
                    let out = base.rotation * attach(azimuth, PI / 2.0) * Vec3::Y;
                    self.corymb_stalk(start, out, axis.at(1.0).position, t)
                }
                _ => {
                    let length = lerp(p.branch_length_bottom, p.branch_length_top, t);
                    let length = length * grown * (1.0 + self.vary(0.45));
                    self.stalk(start, base.direction(), length, 0.5)
                }
            };
            // Indeterminate: the lower flowers open first.
            let size = if p.sub.is_some() { size * grown } else { size };
            let order = if p.top_first { t } else { 1.0 - t };
            self.terminal(end, order + late, size, lerp(1.0, p.sub_count_top, t));
        }
        (axis, heights[0] / total)
    }

    /// A stalk that ends on the flat top above `tip`. `t` = 0 is the edge and
    /// 1 the center.
    fn corymb_stalk(&mut self, start: Frame, out: Vec3, tip: Vec3, t: f32) -> Tip {
        let p = self.params;
        let up = self.root.frame.direction();
        let out = across(out, up);
        // The square root covers the disk evenly.
        let place = (1.0 - t).max(0.0).sqrt();
        let azimuth = out.z.atan2(out.x);
        let slow = self.trend(0, 0.5, azimuth, 0.35);
        let radius = p.branch_length_bottom * place * (1.0 + slow + self.vary(0.12));
        let drop = p.dome * p.branch_length_bottom * place * place;
        let height = p.branch_length_top * (1.0 + self.vary(0.2)) - drop;
        let end = tip + (up * height + out * radius) * self.root.scale;
        // Perpendicular to the dome, and a little more open.
        let lean = (2.0 * p.dome * place).atan() + 0.2 * place;
        let direction = up * lean.cos() + out * lean.sin();
        let direction = turn_to(direction, up * p.tropism.signum(), p.tropism.abs());
        self.stalk_to(start, end, direction)
    }

    /// A stalk from `start` to the point `end`, where it has a `direction`.
    fn stalk_to(&mut self, start: Frame, end: Vec3, direction: Vec3) -> Tip {
        let wander = self.stalk_wander();
        let (a, d) = (start.position, start.direction());
        let length = a.distance(end);
        if length < 1e-4 {
            return Tip {
                frame: Frame::facing(end, direction),
                stalk: None,
            };
        }
        let steps = if self.nesting > 0 { 5 } else { 14 };
        let points: Vec<Vec3> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let s = 1.0 - t;
                // Cubic Bezier curve.
                let b = a + d * (length * 0.36);
                let c = end - direction * (length * 0.36);
                let p = a * s * s * s + (b * s + c * t) * 3.0 * s * t + end * t * t * t;
                p + (wander[0] * s + wander[1] * t) * (0.5 * length * s * t)
            })
            .collect();
        let radius = self.stalk_radius(length, 0.5);
        self.emit_stalk(&points, direction, radius)
    }

    /// `first` is the place of the lowest branch on the `axis`.
    fn ring(&mut self, ring: &'a RingParams, index: u32, axis: &Polyline, first: f32) {
        let tip = axis.at(1.0);
        let up = if self.nesting == 0 {
            // A bent stem still carries it at its end.
            tip.direction()
        } else {
            self.root.frame.direction()
        };
        let count = ring.count.min(200);
        let gap = TAU / count.max(1) as f32;
        for i in 0..count {
            if self.out.sites.len() >= MAX_SITES {
                return;
            }
            let base = axis.at(lerp(first, 1.0, ring.start.clamp(0.0, 1.0)));
            let azimuth =
                ring.turn.to_radians() + 0.7 * index as f32 + gap * i as f32 + self.vary(0.5) * gap;
            let out = across(base.rotation * attach(azimuth, PI / 2.0) * Vec3::Y, up);
            let radius = ring.radius * (1.0 + self.vary(0.3));
            let height = ring.height + self.vary(0.3) * ring.radius;
            let end = tip.position + (up * height + out * radius) * self.root.scale;
            let lean = ring.facing.to_radians() + self.vary(0.8);
            let side = up.cross(out) * self.vary(0.6);
            let direction = (up * lean.cos() + out * lean.sin() + side).normalize_or(up);
            // The stalk leaves the stem halfway between it and the flower.
            let toward = (end - base.position).normalize_or(up);
            let leave = (base.direction() + toward).normalize_or(toward);
            let start = Frame::facing(base.position, leave);
            let Tip { frame, stalk } = self.stalk_to(start, end, direction);
            let size = ring.flower_size * (1.0 + self.vary(0.25));
            self.out.sites.push(Site {
                frame,
                scale: size * self.root.scale,
                age: ring.age.clamp(0.0, 1.0),
                stalk,
                ring: Some(ring),
            });
        }
    }

    /// Dichasium and drepanium: a terminal flower, then one or two branches
    /// with the parameters scaled by the child to parent ratios.
    fn cyme(&mut self, node: Frame, level: u32) {
        let p = self.params;
        // Each level of a dichasium doubles the flowers.
        let fewer = if p.pattern == Pattern::Dichasium {
            -self.share.max(0.01).log2()
        } else {
            (1.0 - self.share) * p.recursion_depth as f32
        };
        let levels = p.recursion_depth.min(MAX_LEVELS);
        let levels = levels.saturating_sub(fewer.max(0.0).round() as u32);
        let power = level as i32;
        let thickness = 0.65 * 0.85f32.powi(power);

        // Determinate: the central flower opens first.
        let age = 1.0 - level as f32 / (levels + 1) as f32;
        let size = p.flower_size_bottom * p.size_ratio.powi(power);
        let head = p.head_length * p.head_ratio.powi(power) * (1.0 + self.vary(0.3));
        let head = self.stalk(node, node.direction(), head, thickness);
        self.terminal(head, age, size, 1.0);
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
            // Some side branches do not develop, more of them far from the root.
            let weak = 0.35 * p.irregularity * level as f32;
            self.draws += 1;
            if sides == 2 && 0.5 + 0.5 * noise(self.seed, self.draws) < weak {
                continue;
            }
            // Azimuth -90 degrees continues the turn of the parent branch.
            let azimuth =
                p.rotation_angle.to_radians() - PI / 2.0 + PI * side as f32 + self.vary(0.5);
            let tilt = tilt * (1.0 + self.vary(0.6));
            self.bract(&node, azimuth, tilt, size, 0.0);
            let start = Frame {
                rotation: node.rotation * attach(azimuth, tilt),
                ..node
            };
            let length = length * (1.0 + self.vary(0.7));
            let end = self.stalk(start, node.direction(), length, thickness).frame;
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

/// The part of `d` that is perpendicular to `up`, as a unit vector.
/// Turn an azimuth toward the front of the axis (+Z).
fn to_one_side(azimuth: f32, amount: f32) -> f32 {
    let front = PI / 2.0;
    let from_front = (azimuth - front + PI).rem_euclid(TAU) - PI;
    front + from_front * (1.0 - amount.clamp(0.0, 1.0))
}

fn across(d: Vec3, up: Vec3) -> Vec3 {
    (d - up * d.dot(up)).normalize_or(up.any_orthonormal_vector())
}

/// Turn unit vector `d` toward `target` by the fraction `k` of their angle.
pub(crate) fn turn_to(d: Vec3, target: Vec3, k: f32) -> Vec3 {
    if k <= 0.0 {
        return d;
    }
    let angle = d.angle_between(target);
    let axis = d.cross(target).normalize_or(d.any_orthonormal_vector());
    Quat::from_axis_angle(axis, angle * k.min(1.0)) * d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(pattern: Pattern) -> InflorescenceParams {
        InflorescenceParams {
            pattern,
            irregularity: 0.0,
            sag: 0.0,
            ..Default::default()
        }
    }

    /// Flower sites of parameters that do not outlive the call.
    fn sites(params: InflorescenceParams) -> Vec<Site<'static>> {
        layout(Box::leak(Box::new(params)), None).sites
    }

    #[test]
    fn one_sided_raceme_faces_the_front() {
        let p = InflorescenceParams {
            branch_count: 30,
            one_sided: 0.6,
            spacing: 0.0,
            ..Default::default()
        };
        assert!(sites(p).iter().all(|s| s.frame.direction().z > -0.1));
    }

    #[test]
    fn site_counts() {
        for pattern in [
            Pattern::Raceme,
            Pattern::Spike,
            Pattern::Corymb,
            Pattern::Umbel,
        ] {
            assert_eq!(
                layout(&params(pattern), None).sites.len(),
                12,
                "{pattern:?}"
            );
        }
        assert_eq!(layout(&params(Pattern::Solitary), None).sites.len(), 1);
        // A full binary tree and a chain, 3 levels below the first flower.
        assert_eq!(layout(&params(Pattern::Dichasium), None).sites.len(), 15);
        assert_eq!(layout(&params(Pattern::Drepanium), None).sites.len(), 4);
    }

    #[test]
    fn down_angle_is_measured_from_the_axis() {
        // The first version measured it from the horizontal.
        let p = InflorescenceParams {
            angle_bottom: 10.0,
            angle_top: 80.0,
            ..params(Pattern::Raceme)
        };
        let l = layout(&p, None);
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
        let l = sites(InflorescenceParams {
            branch_count: 60,
            branch_length_bottom: 2.0,
            dome: 0.0,
            ..params(Pattern::Corymb)
        });
        let heights: Vec<f32> = l.iter().map(|s| s.frame.position.y).collect();
        for h in &heights {
            assert!((h - heights[0]).abs() < 1e-3, "{heights:?}");
        }
        // The length sets the radius, and the disk is covered evenly.
        let out = |s: &Site| s.frame.position.x.hypot(s.frame.position.z);
        let edge = l.iter().map(out).fold(0.0, f32::max);
        assert!((edge - 2.0).abs() < 1e-3, "{edge}");
        let inside = l.iter().filter(|s| out(s) < 2.0 * 0.5f32.sqrt()).count();
        assert!((27..=33).contains(&inside), "{inside}");
    }

    #[test]
    fn a_dome_is_lower_at_the_edge() {
        let l = sites(InflorescenceParams {
            branch_length_bottom: 2.0,
            dome: 0.4,
            ..params(Pattern::Corymb)
        });
        let drop = l[l.len() - 1].frame.position.y - l[0].frame.position.y;
        assert!((drop - 0.8).abs() < 1e-3, "{drop}");
    }

    #[test]
    fn a_ring_has_its_own_count_and_place() {
        for pattern in [Pattern::Corymb, Pattern::Umbel, Pattern::Solitary] {
            let alone = params(pattern);
            let ring = RingParams {
                count: 7,
                radius: 4.0,
                height: 1.5,
                facing: 90.0,
                ..Default::default()
            };
            let both = InflorescenceParams {
                rings: vec![ring],
                ..alone.clone()
            };
            let (alone, both) = (sites(alone), sites(both));
            assert_eq!(both.len(), alone.len() + 7);
            let top = both[alone.len()].frame.position.y;
            for (i, site) in both.iter().enumerate() {
                assert_eq!(site.ring.is_some(), i >= alone.len());
                if i < alone.len() {
                    // The other flowers stay where they are.
                    assert_eq!(site.frame.position, alone[i].frame.position);
                    continue;
                }
                let (p, d) = (site.frame.position, site.frame.direction());
                assert!((p.x.hypot(p.z) - 4.0).abs() < 1e-3 && (p.y - top).abs() < 1e-3);
                assert!(d.dot(Vec3::new(p.x, 0.0, p.z).normalize()) > 0.99);
            }
        }
    }

    #[test]
    fn branches_at_the_top_can_have_fewer_flowers() {
        let mut p = params(Pattern::Raceme);
        p.branch_count = 3;
        p.sub_count_top = 0.25;
        p.sub = Some(Box::new(InflorescenceParams {
            branch_count: 8,
            ..params(Pattern::Raceme)
        }));
        assert_eq!(sites(p).len(), 8 + 5 + 2);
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
        assert_eq!(layout(&p, None).sites.len(), 60);
    }

    #[test]
    fn tropism_turns_flowers_down_and_up() {
        for (tropism, sign) in [(-1.0, -1.0), (1.0, 1.0)] {
            let p = InflorescenceParams {
                tropism,
                ..params(Pattern::Raceme)
            };
            for s in layout(&p, None).sites {
                assert!((s.frame.direction().y - sign).abs() < 1e-2);
            }
        }
        let hard = InflorescenceParams {
            tropism: -1.0,
            stem_hardness: 1.0,
            ..params(Pattern::Raceme)
        };
        assert!(layout(&hard, None).sites[0].frame.direction().y > 0.0);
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
            axis_depth: 1.0,
            peduncle_length: 7.0,
            ..params(Pattern::Solitary)
        };
        let l = layout(&p, None);
        let frames = &l.stems[0].frames;
        let length: f32 = frames
            .windows(2)
            .map(|w| w[0].position.distance(w[1].position))
            .sum();
        assert!((length - 7.0).abs() < 1e-2);
        assert!(frames.iter().any(|f| f.position.z.abs() > 0.1), "has depth");
    }

    #[test]
    fn a_small_change_of_length_does_not_shuffle_the_branches() {
        for pattern in [Pattern::Umbel, Pattern::Raceme] {
            let grown = |length: f32| {
                let p = InflorescenceParams {
                    branch_count: 60,
                    angle_bottom: 120.0,
                    branch_length_bottom: length,
                    irregularity: 0.5,
                    ..params(pattern)
                };
                sites(p)
            };
            let mut before = grown(0.0);
            for i in 1..60 {
                let after = grown(0.1 * i as f32);
                assert_eq!(before.len(), after.len());
                for (a, b) in before.iter().zip(&after) {
                    let moved = a.frame.position.distance(b.frame.position);
                    assert!(moved < 0.35, "{pattern:?} at {i}: {moved}");
                }
                before = after;
            }
        }
    }

    #[test]
    fn stroke_is_drawn_as_seen_from_its_angle() {
        for angle in [0.0f32, 90.0, 200.0] {
            let p = InflorescenceParams {
                axis_stroke: (0..20)
                    .map(|i| floraison_core::Vec2::new((i * i) as f32 / 20.0, i as f32))
                    .collect(),
                axis_angle: angle,
                ..params(Pattern::Solitary)
            };
            let top = layout(&p, None).sites[0].frame.position;
            let (sin, cos) = angle.to_radians().sin_cos();
            // The right side and the direction to a camera at this angle.
            assert!(top.dot(Vec3::new(cos, 0.0, -sin)) > 1.0);
            assert!(top.dot(Vec3::new(sin, 0.0, cos)).abs() < 1e-3);
        }
    }

    #[test]
    fn top_flowers_can_open_first() {
        for top_first in [false, true] {
            let p = InflorescenceParams {
                top_first,
                irregularity: 0.0,
                ..params(Pattern::Raceme)
            };
            let sites = layout(&p, None).sites;
            let (low, high) = (sites[0].age, sites[sites.len() - 1].age);
            assert_eq!(high > low, top_first);
        }
    }

    #[test]
    fn irregular_plants_have_gaps_and_an_uneven_outline() {
        let p = InflorescenceParams {
            branch_count: 60,
            irregularity: 0.5,
            ..params(Pattern::Raceme)
        };
        let l = layout(&p, None);
        assert!((40..60).contains(&l.sites.len()), "{}", l.sites.len());
        // Neighbors differ less than the plant as a whole.
        let builder = |t: f32| {
            Builder {
                params: &p,
                root: l.sites[0],
                nesting: 0,
                seed: 3,
                draws: 0,
                share: 1.0,
                out: &mut Layout::default(),
            }
            .trend(0, t, 0.0, 1.0)
        };
        let values: Vec<f32> = (0..=40).map(|i| builder(i as f32 / 40.0)).collect();
        let range = values.iter().fold(f32::MIN, |a, b| a.max(*b))
            - values.iter().fold(f32::MAX, |a, b| a.min(*b));
        assert!(values.windows(2).all(|w| (w[1] - w[0]).abs() < 0.4 * range));
    }

    #[test]
    fn site_limit_holds() {
        let mut p = params(Pattern::Raceme);
        p.branch_count = 200;
        p.sub = Some(Box::new(p.clone()));
        assert_eq!(layout(&p, None).sites.len(), MAX_SITES);
    }
}
