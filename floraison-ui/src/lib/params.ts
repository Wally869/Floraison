/**
 * Generator parameters. These types and defaults mirror the Rust structs, so
 * the UI state is the generator input and no conversion is necessary.
 * `params.spec.ts` compares the defaults with the Rust defaults.
 *
 * Angles in `Whorl` are in radians. All other angles are in degrees.
 */

/** sRGB, 0 to 1. */
export type Color = [number, number, number];

export interface PetalParams {
	length: number;
	width: number;
	base_width: number;
	heart: number;
	widest: number;
	tip_sharpness: number;
	tip_width: number;
	notch: number;
	fringe: number;
	curl: number;
	tip_curl: number;
	cup: number;
	crease: number;
	pouch: number;
	lateral_curve: number;
	twist: number;
	ruffle_freq: number;
	ruffle_amp: number;
	resolution: number;
	color: Color;
	color_base: Color | null;
	base_extent: number;
	color_edge: Color | null;
	color_vein: Color | null;
	color_spots: Color | null;
}

export interface TubeParams {
	radius: number;
	length: number;
	base_radius: number;
	throat_radius: number;
	mouth_radius: number;
	rim_curl: number;
	lobes: number;
	lobe_depth: number;
	lobe_sharpness: number;
	ruffle_freq: number;
	ruffle_amp: number;
	resolution: number;
	color: Color;
	color_throat: Color;
	throat_extent: number;
	color_star: Color | null;
	color_rim: Color | null;
	color_inside: Color | null;
	color_spots: Color | null;
}

export interface ReceptacleParams {
	height: number;
	base_radius: number;
	bulge_radius: number;
	top_radius: number;
	bulge_position: number;
	dome: number;
	segments: number;
	color: Color;
}

export interface StamenParams {
	filament_length: number;
	filament_radius: number;
	curl: number;
	tip_curl: number;
	anther_length: number;
	anther_width: number;
	anther_angle: number;
	segments: number;
	color: Color;
	anther_color: Color;
}

export interface PistilParams {
	length: number;
	base_radius: number;
	tip_radius: number;
	curl: number;
	ovary_radius: number;
	ovary_length: number;
	stigma_radius: number;
	stigma_lobes: number;
	segments: number;
	color: Color;
	stigma_color: Color;
}

export type Arrangement = 'EvenlySpaced' | 'GoldenSpiral' | { CustomOffset: number };

export interface Whorl {
	count: number;
	indefinite: boolean;
	radius: number;
	inner_radius: number | null;
	pattern: Arrangement;
	rotation_offset: number;
	tilt_angle: number;
	inner_tilt: number | null;
	scale: number;
	inner_scale: number | null;
	shape: PetalParams | null;
}

export interface Jitter {
	position: number;
	angle: number;
	size: number;
	shape: number;
	seed: number;
}

export interface FloralDiagram {
	pistil_whorls: Whorl[];
	stamen_whorls: Whorl[];
	petal_whorls: Whorl[];
	sepal_whorls: Whorl[];
	jitter: Jitter;
}

export interface FlowerParams {
	diagram: FloralDiagram;
	receptacle: ReceptacleParams;
	pistil: PistilParams;
	stamen: StamenParams;
	petal: PetalParams;
	sepal: PetalParams;
	tube: TubeParams | null;
	color_bud: Color | null;
}

export type Pattern =
	| 'Solitary'
	| 'Raceme'
	| 'Spike'
	| 'Corymb'
	| 'Umbel'
	| 'Dichasium'
	| 'Drepanium';

export interface LeafParams {
	count: number;
	per_node: number;
	start: number;
	end: number;
	angle: number;
	rotation_angle: number;
	top_scale: number;
	petiole: number;
	leaflets: number;
	leaflet_fan: number;
	shape: PetalParams;
}

export interface InflorescenceParams {
	pattern: Pattern;
	branch_count: number;
	branches_per_node: number;
	rotation_angle: number;
	one_sided: number;
	peduncle_length: number;
	internode_bottom: number;
	internode_top: number;
	angle_bottom: number;
	angle_top: number;
	branch_length_bottom: number;
	branch_length_top: number;
	dome: number;
	flower_size_bottom: number;
	flower_size_top: number;
	recursion_depth: number;
	head_length: number;
	angle_ratio: number;
	length_ratio: number;
	head_ratio: number;
	size_ratio: number;
	age_distribution: number;
	top_first: boolean;
	wilting: number;
	stem_width: number;
	stem_hardness: number;
	sag: number;
	tropism: number;
	stem_color: Color;
	axis_bend: number;
	axis_stroke: [number, number][];
	axis_depth: number;
	axis_angle: number;
	irregularity: number;
	spacing: number;
	seed: number;
	leaves: LeafParams | null;
	bract: PetalParams | null;
	sub: InflorescenceParams | null;
	sub_count_top: number;
	rings: RingParams[];
}

/** A circle of flowers with its own count and place. */
export interface RingParams {
	count: number;
	radius: number;
	height: number;
	start: number;
	facing: number;
	turn: number;
	flower_size: number;
	age: number;
	/** `null` = the main flower. */
	flower: FlowerParams | null;
}

export type Crown = 'Round' | 'Umbrella' | 'Cone' | 'Column' | 'Vase';

export interface TreeParams {
	crown: Crown;
	height: number;
	trunk: number;
	crown_radius: number;
	stems: number;
	density: number;
	gnarl: number;
	tropism: number;
	weeping: number;
	trunk_width: number;
	twig_width: number;
	bark_color: Color;
	blossoms: number;
	blossom_size: number;
	blossom_tropism: number;
	bloom: number;
	leaf_count: number;
	leaf: PetalParams;
	petiole: number;
	leaflets: number;
	leaflet_fan: number;
	fallen_petals: number;
	seed: number;
}

export interface PlantParams {
	/** Flower models in ascending order of age. The last one is fully open. */
	flowers: FlowerParams[];
	inflorescence: InflorescenceParams | null;
	/** A tree that carries the flowers or the inflorescences. */
	tree: TreeParams | null;
}

// ---------------------------------------------------------------------------
// Constructors: defaults plus overrides
// ---------------------------------------------------------------------------

export const petal = (p: Partial<PetalParams> = {}): PetalParams => ({
	length: 3,
	width: 1.2,
	base_width: 0.4,
	heart: 0,
	widest: 0.5,
	tip_sharpness: 0.4,
	tip_width: 0,
	notch: 0,
	fringe: 0,
	curl: 0,
	tip_curl: 0,
	cup: 0,
	crease: 0,
	pouch: 0,
	lateral_curve: 0,
	twist: 0,
	ruffle_freq: 0,
	ruffle_amp: 0,
	resolution: 14,
	color: [1, 1, 1],
	color_base: null,
	base_extent: 0.35,
	color_edge: null,
	color_vein: null,
	color_spots: null,
	...p
});

export const sepal = (p: Partial<PetalParams> = {}): PetalParams =>
	petal({
		length: 1.2,
		width: 0.5,
		base_width: 0.35,
		widest: 0.35,
		tip_sharpness: 0.8,
		cup: 0.2,
		resolution: 8,
		color: [0.35, 0.55, 0.25],
		...p
	});

export const tube = (p: Partial<TubeParams> = {}): TubeParams => ({
	radius: 0.5,
	length: 2,
	base_radius: 0.2,
	throat_radius: 0.5,
	mouth_radius: 0.9,
	rim_curl: 0.1,
	lobes: 5,
	lobe_depth: 0.2,
	lobe_sharpness: 0.4,
	ruffle_freq: 0,
	ruffle_amp: 0,
	resolution: 12,
	color: [0.55, 0.45, 0.85],
	color_throat: [0.9, 0.9, 0.8],
	throat_extent: 0.3,
	color_star: null,
	color_rim: null,
	color_inside: null,
	color_spots: null,
	...p
});

export const receptacle = (p: Partial<ReceptacleParams> = {}): ReceptacleParams => ({
	height: 0.6,
	base_radius: 0.12,
	bulge_radius: 0.3,
	top_radius: 0.22,
	bulge_position: 0.6,
	dome: 0.08,
	segments: 16,
	color: [0.45, 0.62, 0.3],
	...p
});

export const stamen = (p: Partial<StamenParams> = {}): StamenParams => ({
	filament_length: 1.5,
	filament_radius: 0.03,
	curl: 0,
	tip_curl: 0,
	anther_length: 0.25,
	anther_width: 0.1,
	anther_angle: 0,
	segments: 6,
	color: [0.9, 0.9, 0.7],
	anther_color: [0.85, 0.6, 0.15],
	...p
});

export const pistil = (p: Partial<PistilParams> = {}): PistilParams => ({
	length: 1.8,
	base_radius: 0.07,
	tip_radius: 0.05,
	curl: 0,
	ovary_radius: 0,
	ovary_length: 0.6,
	stigma_radius: 0.12,
	stigma_lobes: 1,
	segments: 8,
	color: [0.65, 0.78, 0.4],
	stigma_color: [0.85, 0.85, 0.45],
	...p
});

export const whorl = (p: Partial<Whorl> = {}): Whorl => ({
	count: 5,
	indefinite: false,
	radius: 0.5,
	inner_radius: null,
	pattern: 'EvenlySpaced',
	rotation_offset: 0,
	tilt_angle: 0,
	inner_tilt: null,
	scale: 1,
	inner_scale: null,
	shape: null,
	...p
});

export const jitter = (p: Partial<Jitter> = {}): Jitter => ({
	position: 0.01,
	angle: 4,
	size: 0.06,
	shape: 0.4,
	seed: 42,
	...p
});

export const leaves = ({
	shape,
	...p
}: Partial<Omit<LeafParams, 'shape'>> & { shape?: Partial<PetalParams> } = {}): LeafParams => ({
	count: 5,
	per_node: 1,
	start: 0.05,
	end: 0.4,
	angle: 40,
	rotation_angle: 137.5,
	top_scale: 0.6,
	petiole: 0.25,
	leaflets: 1,
	leaflet_fan: 0,
	shape: petal({
		width: 0.8,
		base_width: 0.2,
		widest: 0.4,
		tip_sharpness: 0.9,
		curl: -0.2,
		crease: 0.4,
		resolution: 10,
		color: [0.3, 0.5, 0.22],
		...shape
	}),
	...p
});

export const inflorescence = (p: Partial<InflorescenceParams> = {}): InflorescenceParams => ({
	pattern: 'Raceme',
	branch_count: 12,
	branches_per_node: 1,
	rotation_angle: 137.5,
	one_sided: 0,
	peduncle_length: 4,
	internode_bottom: 1.2,
	internode_top: 0.5,
	angle_bottom: 65,
	angle_top: 25,
	branch_length_bottom: 1.5,
	branch_length_top: 0.6,
	dome: 0.15,
	flower_size_bottom: 0.6,
	flower_size_top: 0.4,
	recursion_depth: 3,
	head_length: 0.8,
	angle_ratio: 1,
	length_ratio: 0.75,
	head_ratio: 0.8,
	size_ratio: 0.9,
	age_distribution: 0.5,
	top_first: false,
	wilting: 0,
	stem_width: 0.09,
	stem_hardness: 0,
	sag: 0.4,
	tropism: 0,
	stem_color: [0.38, 0.55, 0.27],
	axis_bend: 0,
	axis_stroke: [],
	axis_depth: 0,
	axis_angle: 0,
	irregularity: 0.35,
	spacing: 0.7,
	seed: 1,
	leaves: null,
	bract: null,
	sub: null,
	sub_count_top: 1,
	rings: [],
	...p
});

export const flowerRing = (p: Partial<RingParams> = {}): RingParams => ({
	count: 8,
	radius: 3,
	height: 0.5,
	start: 0.5,
	facing: 30,
	turn: 0,
	flower_size: 0.6,
	age: 1,
	flower: null,
	...p
});

export const tree = ({
	leaf,
	...p
}: Partial<Omit<TreeParams, 'leaf'>> & { leaf?: Partial<PetalParams> } = {}): TreeParams => ({
	crown: 'Round',
	height: 24,
	trunk: 0.25,
	crown_radius: 9,
	stems: 1,
	density: 700,
	gnarl: 0.35,
	tropism: 0.1,
	weeping: 0,
	trunk_width: 0.75,
	twig_width: 0.05,
	bark_color: [0.33, 0.25, 0.21],
	blossoms: 450,
	blossom_size: 0.4,
	blossom_tropism: 0,
	bloom: 0.85,
	leaf_count: 500,
	leaf: petal({
		length: 1.3,
		width: 0.6,
		base_width: 0.12,
		widest: 0.45,
		tip_sharpness: 0.8,
		curl: -0.12,
		crease: 0.3,
		resolution: 4,
		color: [0.36, 0.55, 0.24],
		...leaf
	}),
	petiole: 0.25,
	leaflets: 1,
	leaflet_fan: 0,
	fallen_petals: 120,
	seed: 1,
	...p
});

export const flower = (p: Partial<FlowerParams> = {}): FlowerParams => ({
	diagram: {
		pistil_whorls: [whorl({ count: 1, radius: 0 })],
		stamen_whorls: [whorl({ radius: 0.25, tilt_angle: 0.4 })],
		petal_whorls: [whorl({ tilt_angle: 1.2 })],
		sepal_whorls: [],
		jitter: jitter()
	},
	receptacle: receptacle(),
	pistil: pistil(),
	stamen: stamen(),
	petal: petal(),
	sepal: sepal(),
	tube: null,
	color_bud: null,
	...p
});

/** Approximate number of flowers of an inflorescence. */
export function flowerCount(p: InflorescenceParams, share = 1): number {
	const own = Math.max(1, Math.round(p.branch_count * share));
	const ends =
		p.pattern === 'Solitary'
			? 1
			: p.pattern === 'Dichasium'
				? 2 ** (p.recursion_depth + 1) - 1
				: p.pattern === 'Drepanium'
					? p.recursion_depth + 1
					: own;
	const rings = p.rings.reduce((sum, r) => sum + r.count, 0);
	if (!p.sub) return ends + rings;
	let sum = rings;
	for (let i = 0; i < ends; i++) {
		const t = ends > 1 ? i / (ends - 1) : 0;
		sum += flowerCount(p.sub, 1 + (p.sub_count_top - 1) * t);
	}
	return sum;
}
