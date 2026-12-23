/** Descriptions of the parameter fields. The panel makes its controls from them. */

import type {
	InflorescenceParams,
	Jitter,
	LeafParams,
	Crown,
	Pattern,
	PetalParams,
	PistilParams,
	ReceptacleParams,
	StamenParams,
	TreeParams,
	TubeParams,
	RingParams,
	FlowerParams
} from './params';

interface Base<T> {
	key: keyof T & string;
	label: string;
	hint?: string;
}
interface RangeField<T> extends Base<T> {
	kind: 'range';
	min: number;
	max: number;
	step: number;
	unit?: string;
}
interface ColorField<T> extends Base<T> {
	kind: 'color';
	/** The color can be absent (`null`). */
	optional?: boolean;
}
export type Field<T> = RangeField<T> | ColorField<T>;

const range =
	<T>() =>
	(
		key: keyof T & string,
		label: string,
		min: number,
		max: number,
		step = 0.01,
		extra: { unit?: string; hint?: string } = {}
	): Field<T> => ({ kind: 'range', key, label, min, max, step, ...extra });

const color =
	<T>() =>
	(key: keyof T & string, label: string, optional = false): Field<T> => ({
		kind: 'color',
		key,
		label,
		optional
	});

const p = range<PetalParams>();
const pc = color<PetalParams>();
export const petalFields: Field<PetalParams>[] = [
	pc('color', 'Color'),
	pc('color_base', 'Base color', true),
	pc('color_edge', 'Edge color', true),
	pc('color_vein', 'Vein color', true),
	pc('color_spots', 'Spots color', true),
	p('base_extent', 'Base color extent', 0.05, 1),
	p('length', 'Length', 0.1, 10, 0.05),
	p('width', 'Width', 0.05, 6, 0.05),
	p('base_width', 'Base width', 0.05, 2),
	p('heart', 'Heart-shaped base', 0, 0.5, 0.01, { hint: 'Length of the two lobes at the base' }),
	p('widest', 'Widest point', 0.05, 0.95, 0.01, { hint: '0 = base, 1 = tip' }),
	p('tip_sharpness', 'Tip sharpness', 0, 1, 0.01, { hint: '0 = rounded, 1 = pointed' }),
	p('tip_width', 'Tip width', 0, 1),
	p('notch', 'Notch', 0, 0.4, 0.01, { hint: 'Needs a tip width' }),
	p('fringe', 'Fringe', 0, 0.4, 0.01, { hint: 'Needs a tip width' }),
	p('curl', 'Curl', -1.5, 1.5, 0.01, { hint: '+ = toward the axis, 1 = half a turn' }),
	p('tip_curl', 'Tip curl', -1.5, 1.5),
	p('cup', 'Cup', -1, 1, 0.01, { hint: '1 = closed tube' }),
	p('crease', 'Crease', 0, 1),
	p('pouch', 'Pouch', 0, 1, 0.01, { hint: '1 = half of a closed heart, as in the bleeding heart' }),
	p('lateral_curve', 'Sideways bend', -0.5, 0.5),
	p('twist', 'Twist', -180, 180, 1, { unit: '°' }),
	p('ruffle_freq', 'Ruffle waves', 0, 12, 0.1),
	p('ruffle_amp', 'Ruffle height', 0, 0.5),
	p('resolution', 'Resolution', 3, 48, 1)
];

const t = range<TubeParams>();
const tc = color<TubeParams>();
export const tubeFields: Field<TubeParams>[] = [
	tc('color', 'Color'),
	tc('color_throat', 'Throat color'),
	t('throat_extent', 'Throat color extent', 0.05, 1),
	tc('color_star', 'Star color', true),
	tc('color_rim', 'Rim color', true),
	tc('color_inside', 'Inside color', true),
	tc('color_spots', 'Spots color, needs an inside color', true),
	t('radius', 'Diagram radius', 0, 1),
	t('length', 'Length', 0.1, 6, 0.05),
	t('base_radius', 'Base radius', 0.05, 1.5),
	t('throat_radius', 'Throat radius', 0.05, 3),
	t('mouth_radius', 'Mouth radius', 0.05, 4),
	t('rim_curl', 'Rim curl', 0, 1),
	t('lobes', 'Lobes', 1, 12, 1),
	t('lobe_depth', 'Lobe depth', 0, 0.95),
	t('lobe_sharpness', 'Lobe sharpness', 0, 1),
	t('ruffle_freq', 'Ruffle waves', 0, 30, 1),
	t('ruffle_amp', 'Ruffle height', 0, 0.4),
	t('resolution', 'Resolution', 4, 36, 1)
];

const r = range<ReceptacleParams>();
export const receptacleFields: Field<ReceptacleParams>[] = [
	color<ReceptacleParams>()('color', 'Color'),
	r('height', 'Height', 0.05, 5),
	r('base_radius', 'Base radius', 0.02, 1),
	r('bulge_radius', 'Bulge radius', 0.02, 2.5),
	r('bulge_position', 'Bulge position', 0.05, 0.95),
	r('top_radius', 'Top radius', 0.02, 2.5),
	r('dome', 'Dome height', 0, 1.5),
	r('segments', 'Resolution', 6, 40, 1)
];

const s = range<StamenParams>();
const sc = color<StamenParams>();
export const stamenFields: Field<StamenParams>[] = [
	sc('color', 'Filament color'),
	sc('anther_color', 'Anther color'),
	s('filament_length', 'Filament length', 0, 8, 0.05),
	s('filament_radius', 'Filament radius', 0.005, 0.15, 0.001),
	s('curl', 'Curl', -1, 1),
	s('tip_curl', 'Tip curl', -1, 1),
	s('anther_length', 'Anther length', 0.02, 1.2),
	s('anther_width', 'Anther width', 0.02, 0.5),
	s('anther_angle', 'Anther angle', 0, 90, 1, { unit: '°' }),
	s('segments', 'Resolution', 3, 16, 1)
];

const i = range<PistilParams>();
const ic = color<PistilParams>();
export const pistilFields: Field<PistilParams>[] = [
	ic('color', 'Color'),
	ic('stigma_color', 'Stigma color'),
	i('length', 'Length', 0, 8, 0.05),
	i('base_radius', 'Base radius', 0.01, 0.6),
	i('tip_radius', 'Tip radius', 0.01, 0.6),
	i('curl', 'Curl', -1, 1),
	i('ovary_radius', 'Ovary radius', 0, 1),
	i('ovary_length', 'Ovary length', 0.05, 1),
	i('stigma_radius', 'Stigma radius', 0, 0.5),
	i('stigma_lobes', 'Stigma lobes', 1, 12, 1),
	i('segments', 'Resolution', 4, 24, 1)
];

const j = range<Jitter>();
export const jitterFields: Field<Jitter>[] = [
	j('position', 'Position', 0, 0.2),
	j('angle', 'Angle', 0, 30, 0.5, { unit: '°' }),
	j('size', 'Size', 0, 0.5),
	j('shape', 'Petal shape', 0, 1),
	j('seed', 'Seed', 1, 9999, 1)
];

/** Fields that the leaves of a stem and of a tree both have. */
const compoundLeaf = [
	range<LeafParams & TreeParams>()('petiole', 'Leaf stalk', 0, 1.5, 0.01, {
		hint: 'Length compared to the blade. 0 = the blade starts on the stem'
	}),
	range<LeafParams & TreeParams>()('leaflets', 'Leaflets', 1, 31, 1, {
		hint: '1 = simple leaf. Needs a leaf stalk'
	}),
	range<LeafParams & TreeParams>()('leaflet_fan', 'Leaflet fan', 0, 1, 0.01, {
		hint: '0 = like a feather, 1 = like a hand'
	})
];

const l = range<LeafParams>();
export const leafFields: Field<LeafParams>[] = [
	l('count', 'Count', 1, 40, 1),
	l('per_node', 'Leaves per node', 1, 10, 1),
	l('start', 'Lowest position', 0, 1),
	l('end', 'Highest position', 0, 1),
	l('angle', 'Down angle', 0, 150, 1, { unit: '°' }),
	l('rotation_angle', 'Rotation angle', 0, 360, 0.5, { unit: '°' }),
	l('top_scale', 'Size at the top', 0.1, 2),
	...(compoundLeaf as Field<LeafParams>[])
];

const n = range<InflorescenceParams>();
const deg = { unit: '°' };
const flowerSizes = [
	n('flower_size_bottom', 'Flower size, bottom', 0.05, 2),
	n('flower_size_top', 'Flower size, top', 0.05, 2)
];
const racemose = [
	n('branch_count', 'Branches', 1, 150, 1),
	n('branches_per_node', 'Branches per node', 1, 12, 1),
	n('rotation_angle', 'Rotation angle', 0, 360, 0.5, deg),
	n('one_sided', 'One-sided', 0, 1, 0.01, { hint: '1 = all branches on the front' }),
	n('internode_bottom', 'Internode, bottom', 0, 4),
	n('internode_top', 'Internode, top', 0, 4),
	n('angle_bottom', 'Down angle, bottom', 0, 170, 1, deg),
	n('angle_top', 'Down angle, top', 0, 170, 1, deg)
];
const cyme = [
	n('recursion_depth', 'Levels', 0, 7, 1),
	n('rotation_angle', 'Rotation angle', 0, 360, 0.5, deg),
	n('branch_length_bottom', 'Branch length', 0, 6),
	n('head_length', 'Head length', 0, 6),
	n('angle_bottom', 'Branch angle', 0, 120, 1, deg),
	n('flower_size_bottom', 'Flower size', 0.05, 2),
	n('length_ratio', 'Length ratio, child to parent', 0.2, 1.5),
	n('head_ratio', 'Head ratio, child to parent', 0.2, 1.5),
	n('angle_ratio', 'Angle ratio, child to parent', 0.2, 1.5),
	n('size_ratio', 'Size ratio, child to parent', 0.2, 1.5)
];

/** The parameters that have an effect for each pattern (paper figure 13). */
const patternFields: Record<Pattern, Field<InflorescenceParams>[]> = {
	Solitary: [n('flower_size_top', 'Flower size', 0.05, 2)],
	Raceme: [
		...racemose,
		n('branch_length_bottom', 'Branch length, bottom', 0, 8),
		n('branch_length_top', 'Branch length, top', 0, 8),
		...flowerSizes
	],
	Spike: [...racemose, ...flowerSizes],
	Corymb: [
		...racemose,
		n('branch_length_bottom', 'Radius of the flat top', 0, 8),
		n('branch_length_top', 'Height of the flat top', 0, 8),
		n('dome', 'Dome', 0, 1, 0.01, { hint: '0 = flat, 1 = the edge is much lower than the center' }),
		...flowerSizes
	],
	Umbel: [
		n('branch_count', 'Branches', 1, 250, 1),
		n('rotation_angle', 'Rotation angle', 0, 360, 0.5, deg),
		n('angle_bottom', 'Down angle, edge', 0, 180, 1, deg),
		n('angle_top', 'Down angle, center', 0, 180, 1, deg),
		n('branch_length_bottom', 'Branch length, edge', 0, 8),
		n('branch_length_top', 'Branch length, center', 0, 8),
		n('flower_size_bottom', 'Flower size, edge', 0.05, 2),
		n('flower_size_top', 'Flower size, center', 0.05, 2)
	],
	Dichasium: cyme,
	Drepanium: cyme
};

/**
 * The same, with labels that say which layer they change. `compound`: each
 * branch carries a cluster. `level` 0 is the main axis.
 */
export const layerFields = (
	pattern: Pattern,
	level: number,
	compound: boolean
): Field<InflorescenceParams>[] => {
	if (level === 0 && !compound) return patternFields[pattern];
	const names: [string, string][] = compound
		? [
				['Branches', 'Clusters'],
				['Branch length', 'Cluster stalk'],
				['Flower size', 'Cluster size']
			]
		: [
				['Branches', 'Flowers per cluster'],
				['Branch length', 'Flower stalk']
			];
	const rename = (label: string) => {
		const name = names.find(([from]) => label === from || label.startsWith(`${from},`));
		return name ? label.replace(name[0], name[1]) : label;
	};
	const fields = patternFields[pattern].map((f) => ({ ...f, label: rename(f.label) }));
	const cyme = pattern === 'Solitary' || pattern === 'Dichasium' || pattern === 'Drepanium';
	if (!compound || cyme) return fields;
	const label =
		pattern === 'Umbel' ? 'Flowers in the center clusters' : 'Flowers in the top clusters';
	const hint = 'Compared with the clusters at the other end. 1 = the same number';
	return [...fields, n('sub_count_top', label, 0.05, 3, 0.01, { hint })];
};

export const budFields: Field<FlowerParams>[] = [
	color<FlowerParams>()('color_bud', 'Bud color', true)
];

const g = range<RingParams>();
export const ringFields: Field<RingParams>[] = [
	g('count', 'Flowers', 0, 40, 1),
	g('radius', 'Distance from the stem', 0, 10),
	g('height', 'Height', -6, 6, 0.01, { hint: 'Compared with the end of the stem' }),
	g('facing', 'Facing', 0, 180, 1, { unit: '°', hint: '0 = up, 90 = outward, 180 = down' }),
	g('flower_size', 'Flower size', 0.05, 2),
	g('age', 'Age', 0, 1, 0.01, { hint: '0 = buds, 1 = open' }),
	g('start', 'Start of the stalks', 0, 1, 0.01, {
		hint: '0 = at the lowest branch, 1 = at the end of the stem'
	}),
	g('turn', 'Turn', 0, 360, 1, { unit: '°' })
];

export const patternNames: Record<Pattern, string> = {
	Solitary: 'Solitary (one flower)',
	Raceme: 'Raceme',
	Spike: 'Spike',
	Corymb: 'Corymb',
	Umbel: 'Umbel',
	Dichasium: 'Dichasium',
	Drepanium: 'Drepanium'
};

export const stemFields: Field<InflorescenceParams>[] = [
	color<InflorescenceParams>()('stem_color', 'Stem color'),
	n('stem_width', 'Stem width', 0.01, 0.5),
	n('peduncle_length', 'Length below the flowers', 0, 20, 0.1),
	n('axis_bend', 'Axis bend', -1.2, 1.2, 0.01, { hint: '1 = half a turn' }),
	n('tropism', 'Tropism', -1, 1, 0.01, { hint: '- = flowers droop, + = flowers go up' }),
	n('sag', 'Sag', 0, 1.5, 0.01, { hint: 'Long thin stalks bend under their weight' }),
	n('stem_hardness', 'Stem hardness', 0, 1, 0.01, { hint: 'Resistance to sag and tropism' })
];

export const sketchFields: Field<InflorescenceParams>[] = [
	n('axis_angle', 'Turn the sketch', 0, 360, 1, deg),
	n('axis_depth', 'Depth of the sketch', 0, 1, 0.01, {
		hint: '0 = as drawn. 1 = an S becomes a spiral'
	})
];

export const naturalFields: Field<InflorescenceParams>[] = [
	n('irregularity', 'Irregularity', 0, 1, 0.01, { hint: '0 = perfectly regular' }),
	n('spacing', 'Room between flowers', 0, 1.5, 0.01, {
		hint: 'Flowers bend their stalks until they do not overlap'
	}),
	n('seed', 'Seed', 1, 9999, 1)
];

const w = range<TreeParams>();
export const branchFields: Field<TreeParams>[] = [
	w('height', 'Height', 6, 50, 0.5),
	w('crown_radius', 'Crown radius', 2, 25, 0.5),
	w('trunk', 'Bare trunk', 0, 0.8, 0.01, { hint: 'Fraction of the height' }),
	w('stems', 'Trunks', 1, 9, 1, { hint: 'More than one makes a shrub' }),
	w('density', 'Branch density', 50, 1500, 10),
	w('gnarl', 'Gnarl', 0, 1),
	w('tropism', 'Branch direction', -0.6, 0.6, 0.01, { hint: '- = down, + = up' }),
	w('weeping', 'Weeping', 0, 0.7, 0.01, { hint: 'Length of the hanging shoots' }),
	w('trunk_width', 'Trunk width', 0.1, 2.5),
	w('twig_width', 'Twig width', 0.02, 0.2),
	color<TreeParams>()('bark_color', 'Bark color')
];
/** The ones that are always visible. */
export const treeFields: Field<TreeParams>[] = [
	w('seed', 'Seed', 1, 9999, 1),
	w('blossoms', 'Blossoms', 0, 1200, 5, { hint: 'Flowers, or inflorescences if enabled' }),
	w('blossom_size', 'Blossom size', 0.05, 1.5),
	w('blossom_tropism', 'Blossom direction', -1, 1, 0.01, { hint: '-1 = hang, +1 = stand up' }),
	w('bloom', 'Bloom', 0, 1, 0.01, { hint: '0 = all buds, 1 = all open' }),
	w('fallen_petals', 'Fallen petals', 0, 1000, 10)
];
export const treeLeafFields: Field<TreeParams>[] = [
	w('leaf_count', 'Count', 0, 3000, 10),
	...(compoundLeaf as Field<TreeParams>[])
];
export const crownNames: Record<Crown, string> = {
	Round: 'Round',
	Umbrella: 'Umbrella',
	Cone: 'Cone',
	Column: 'Column',
	Vase: 'Vase'
};

export const ageFields: Field<InflorescenceParams>[] = [
	n('age_distribution', 'Age', 0, 1, 0.01, { hint: '0 = all buds, 1 = all open' }),
	n('wilting', 'Wilting', 0, 1)
];
