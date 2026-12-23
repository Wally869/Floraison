use floraison_components::{FlowerParams, PetalParams};
use floraison_core::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Branching pattern.
///
/// The compound patterns of the paper are not separate cases: set
/// [`InflorescenceParams::sub`] and each branch ends in an inflorescence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    /// One flower on a stem.
    Solitary,
    /// Indeterminate: stalked flowers along an axis.
    Raceme,
    /// Indeterminate: stalkless flowers along an axis.
    Spike,
    /// Indeterminate: a raceme whose stalks all end on a flat top or a low dome.
    Corymb,
    /// Indeterminate: all stalks start at one point.
    Umbel,
    /// Determinate: two branches at each node, below a terminal flower.
    Dichasium,
    /// Determinate: one branch at each node. With a rotation angle of 0 it
    /// curls in a plane (drepanium). 180 gives a zigzag, other values a helix
    /// (bostryx).
    Drepanium,
}

impl Pattern {
    pub fn is_determinate(self) -> bool {
        matches!(self, Pattern::Dichasium | Pattern::Drepanium)
    }
}

/// Parameters of an inflorescence.
///
/// Pairs named `*_bottom` and `*_top` are interpolated along the axis. For an
/// umbel, bottom is the outer edge and top is the center. Angles are in degrees.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InflorescenceParams {
    pub pattern: Pattern,
    /// Number of branches. Not used by determinate patterns.
    pub branch_count: u32,
    /// Branches per node: 1 = alternate, 2 = opposite, more = whorled.
    pub branches_per_node: u32,
    /// Rotation around the axis from one node to the next.
    pub rotation_angle: f32,
    /// Turns the branches toward one side of the axis. 0 = all around it, 1 = all
    /// on one side. Racemes, spikes and corymbs only.
    pub one_sided: f32,

    /// Bare stem below the first node ("base length" in the paper).
    pub peduncle_length: f32,
    pub internode_bottom: f32,
    pub internode_top: f32,
    /// Down angle: from the axis direction to the branch direction.
    pub angle_bottom: f32,
    pub angle_top: f32,
    /// For a corymb this is the radius of the flat top.
    pub branch_length_bottom: f32,
    /// For a corymb this is the height of the flat top above the axis tip.
    pub branch_length_top: f32,
    /// How much the edge of a corymb is lower than its center, as a fraction
    /// of the radius.
    pub dome: f32,
    pub flower_size_bottom: f32,
    pub flower_size_top: f32,

    /// Branching levels of a determinate pattern.
    pub recursion_depth: u32,
    /// Stalk between a node and its terminal flower, determinate patterns.
    pub head_length: f32,
    /// Child to parent ratios, determinate patterns.
    pub angle_ratio: f32,
    pub length_ratio: f32,
    pub head_ratio: f32,
    pub size_ratio: f32,

    /// 0 = all buds, 0.5 = natural gradient, 1 = all open.
    pub age_distribution: f32,
    /// The top flowers open first. Racemes, spikes and corymbs only.
    pub top_first: bool,
    /// How much the oldest flowers are wilted, 0 to 1.
    pub wilting: f32,

    /// Radius of the main stem.
    pub stem_width: f32,
    /// 1 = stalks ignore `tropism` and `sag`.
    pub stem_hardness: f32,
    /// How much thin and long stalks bend down from their own weight.
    pub sag: f32,
    /// Stalks bend up toward light (+1) or down with gravity (-1).
    pub tropism: f32,
    pub stem_color: Vec3,
    /// Bend of the axis when there is no stroke. 1 = half a turn.
    pub axis_bend: f32,
    /// Freehand axis in the XY plane, any scale. The depth is reconstructed as
    /// in the paper. Empty = use `axis_bend`.
    pub axis_stroke: Vec<Vec2>,
    /// 0 = the stem stays in the plane of the stroke, 1 = constant curvature.
    pub axis_depth: f32,
    /// Turns the plane of the stroke around the vertical, in degrees. 0 = the
    /// stroke is as drawn when seen from +Z.
    pub axis_angle: f32,

    /// Random differences between branches, and bends in the stems, 0 to 1.
    pub irregularity: f32,
    /// 1 = flowers push each other apart until they do not overlap.
    pub spacing: f32,
    pub seed: u32,

    pub leaves: Option<LeafParams>,
    /// Bract below each branch.
    pub bract: Option<PetalParams>,
    /// Inflorescence at the end of each branch in place of a flower.
    pub sub: Option<Box<InflorescenceParams>>,
    /// Number of branches of the top `sub`, compared with the bottom one. For
    /// an umbel, the center compared with the edge.
    pub sub_count_top: f32,
    /// Flowers around the others that have their own count and place.
    pub rings: Vec<RingParams>,
}

/// A circle of flowers around the axis, separate from the other branches.
///
/// Its place is given directly, and the stalks grow to it. An example is the
/// circle of large sterile flowers of a lacecap hydrangea.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RingParams {
    pub count: u32,
    /// Distance of the flowers from the axis.
    pub radius: f32,
    /// Height of the flowers above the end of the axis.
    pub height: f32,
    /// Where the stalks start: 0 = lowest branch, 1 = end of the axis.
    pub start: f32,
    /// Direction of the flowers in degrees: 0 = up, 90 = outward, 180 = down.
    pub facing: f32,
    /// Turn of the ring around the axis, in degrees.
    pub turn: f32,
    pub flower_size: f32,
    /// 0 = buds, 1 = open.
    pub age: f32,
    /// None = the same flower as the other branches.
    pub flower: Option<FlowerParams>,
}

impl Default for RingParams {
    fn default() -> Self {
        Self {
            count: 8,
            radius: 3.0,
            height: 0.5,
            start: 0.5,
            facing: 30.0,
            turn: 0.0,
            flower_size: 0.6,
            age: 1.0,
            flower: None,
        }
    }
}

impl Default for InflorescenceParams {
    fn default() -> Self {
        Self {
            pattern: Pattern::Raceme,
            branch_count: 12,
            branches_per_node: 1,
            rotation_angle: 137.5,
            one_sided: 0.0,
            peduncle_length: 4.0,
            internode_bottom: 1.2,
            internode_top: 0.5,
            angle_bottom: 65.0,
            angle_top: 25.0,
            branch_length_bottom: 1.5,
            branch_length_top: 0.6,
            dome: 0.15,
            flower_size_bottom: 0.6,
            flower_size_top: 0.4,
            recursion_depth: 3,
            head_length: 0.8,
            angle_ratio: 1.0,
            length_ratio: 0.75,
            head_ratio: 0.8,
            size_ratio: 0.9,
            age_distribution: 0.5,
            top_first: false,
            wilting: 0.0,
            stem_width: 0.09,
            stem_hardness: 0.0,
            sag: 0.4,
            tropism: 0.0,
            stem_color: Vec3::new(0.38, 0.55, 0.27),
            axis_bend: 0.0,
            axis_stroke: Vec::new(),
            axis_depth: 0.0,
            axis_angle: 0.0,
            irregularity: 0.35,
            spacing: 0.7,
            seed: 1,
            leaves: None,
            bract: None,
            sub: None,
            sub_count_top: 1.0,
            rings: Vec::new(),
        }
    }
}

/// Leaves on the main axis.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LeafParams {
    pub count: u32,
    pub per_node: u32,
    /// Range on the axis as fractions of its length.
    pub start: f32,
    pub end: f32,
    /// Angle from the axis, in degrees.
    pub angle: f32,
    pub rotation_angle: f32,
    /// Size of the last leaf relative to the first.
    pub top_scale: f32,
    /// Length of the leaf stalk as a fraction of the blade. 0 = none, and the
    /// base of the blade lies around the stem.
    pub petiole: f32,
    /// 1 = simple leaf. More = compound leaf, and `shape` is one leaflet.
    pub leaflets: u32,
    /// 0 = leaflets in pairs along a midrib, 1 = all from one point.
    pub leaflet_fan: f32,
    pub shape: PetalParams,
}

impl Default for LeafParams {
    fn default() -> Self {
        Self {
            count: 5,
            per_node: 1,
            start: 0.05,
            end: 0.4,
            angle: 40.0,
            rotation_angle: 137.5,
            top_scale: 0.6,
            petiole: 0.25,
            leaflets: 1,
            leaflet_fan: 0.0,
            shape: PetalParams {
                length: 3.0,
                width: 0.8,
                base_width: 0.2,
                widest: 0.4,
                tip_sharpness: 0.9,
                curl: -0.2,
                crease: 0.4,
                resolution: 10,
                color: Vec3::new(0.3, 0.5, 0.22),
                ..PetalParams::default()
            },
        }
    }
}
