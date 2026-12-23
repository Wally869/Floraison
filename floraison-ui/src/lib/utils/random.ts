/** Random plants. The choices follow common floral forms, not free numbers. */

import {
	inflorescence,
	leaves,
	petal,
	tree,
	type Color,
	type FlowerParams,
	type InflorescenceParams,
	type Pattern,
	type PetalParams,
	type PlantParams,
	type TreeParams,
	type Whorl
} from '../params';
import { build, fill, pair, ring, single, spiral } from '../presets/build';
import { hslToRgb } from './colors';

type Rng = () => number;

const tools = (rng: Rng) => {
	const range = (min: number, max: number) => min + rng() * (max - min);
	return {
		range,
		int: (min: number, max: number) => Math.floor(range(min, max + 1)),
		pick: <T>(items: readonly T[]): T => items[Math.floor(rng() * items.length)],
		chance: (p: number) => rng() < p
	};
};
type Tools = ReturnType<typeof tools>;

/** Petal hues that occur in nature: no pure green, and few cyan ones. */
const HUES = [0, 0.02, 0.06, 0.11, 0.14, 0.62, 0.68, 0.75, 0.82, 0.88, 0.93, 0.97];

function palette(t: Tools) {
	const hue = t.pick(HUES) + t.range(-0.02, 0.02);
	const white = t.chance(0.18);
	const main = hslToRgb(hue, white ? 0.3 : t.range(0.6, 0.95), white ? 0.96 : t.range(0.45, 0.78));
	const accent = hslToRgb(hue + t.pick([-0.08, 0.05, 0.12, 0.45]), 0.75, t.range(0.25, 0.75));
	return { main, accent, dark: hslToRgb(hue, 0.6, 0.22), throat: hslToRgb(0.14, 0.7, 0.8) };
}

function randomFlower(t: Tools, small: boolean) {
	const colors = palette(t);
	const merosity = t.pick([3, 4, 5, 5, 5, 6, 6, 8]);
	const tilt = t.range(35, 85);
	const shape: Partial<PetalParams> = {
		length: t.range(2, 3.6),
		width: t.range(0.7, 2.6),
		base_width: t.range(0.2, 0.6),
		widest: t.range(0.35, 0.7),
		tip_sharpness: t.range(0, 0.9),
		curl: t.range(-0.3, 0.25),
		tip_curl: t.range(-0.4, 0.1),
		cup: t.range(0, 0.3),
		crease: t.chance(0.3) ? t.range(0.1, 0.4) : 0,
		resolution: small ? 9 : 18,
		color: colors.main,
		color_base: t.chance(0.6) ? colors.accent : null,
		color_edge: t.chance(0.3) ? colors.accent : null,
		color_vein: t.chance(0.25) ? colors.accent : null
	};
	if (t.chance(0.3)) {
		shape.tip_width = t.range(0.25, 0.7);
		shape.notch = t.chance(0.5) ? t.range(0.05, 0.2) : 0;
		shape.fringe = t.chance(0.25) ? t.range(0.03, 0.15) : 0;
	}
	if (t.chance(0.35)) {
		shape.ruffle_freq = t.range(1.5, 4);
		shape.ruffle_amp = t.range(0.04, 0.14);
	}
	const sepals = [ring(merosity, 0.75, t.range(30, 110), { offset: 180 / merosity })];
	const center = {
		stamens: [ring(merosity * t.pick([1, 2]), 0.3, t.range(8, 35))],
		pistils: [ring(1, 0, 0)],
		stamen: {
			filament_length: t.range(0.6, 2.4),
			anther_length: t.range(0.12, 0.5),
			anther_width: t.range(0.08, 0.16),
			anther_angle: t.pick([0, 0, 80]),
			anther_color: t.pick([colors.dark, hslToRgb(0.12, 0.85, 0.5)])
		},
		pistil: { length: t.range(0.6, 2.6), stigma_lobes: t.pick([1, 1, 3, 5]) }
	};

	switch (t.pick(['open', 'open', 'double', 'head', 'bell', 'bilateral'] as const)) {
		case 'open': {
			const petals: Whorl[] = [ring(merosity, 0.55, tilt)];
			if (t.chance(0.4)) petals.push(ring(merosity, 0.65, tilt + 8, { offset: 180 / merosity }));
			return build({ petals, sepals, petal: shape, ...center });
		}
		case 'double':
			return build({
				petals: [spiral(t.int(14, small ? 18 : 45), [0.05, 0.6], [5, 85], { innerScale: 0.6 })],
				sepals,
				petal: { ...shape, curl: t.range(0.05, 0.3), cup: t.range(0.1, 0.45) },
				jitter: { angle: t.range(0, 8), size: 0.05 }
			});
		case 'head':
			return build({
				petals: [ring(t.pick([8, 13, 21]), 0.65, t.range(65, 115))],
				stamens: [fill([0, 0.58], [0, 40], { scale: small ? 1.8 : 1 })],
				sepals: [ring(13, 0.85, 95)],
				petal: { ...shape, width: t.range(0.5, 1.2), curl: 0, cup: 0.05 },
				stamen: {
					filament_length: 0.12,
					filament_radius: 0.03,
					anther_length: 0.16,
					anther_width: 0.11,
					segments: 4,
					anther_color: t.pick([hslToRgb(0.12, 0.9, 0.5), hslToRgb(0.07, 0.6, 0.25)])
				},
				receptacle: {
					height: 0.4,
					bulge_radius: 0.6,
					top_radius: t.range(0.5, 0.9),
					dome: t.range(0.1, 0.8)
				}
			});
		case 'bell': {
			const throat = t.range(0.4, 1);
			return build({
				...center,
				sepals,
				tube: {
					length: t.range(1.8, 3.4),
					base_radius: t.range(0.2, 0.4),
					throat_radius: throat,
					mouth_radius: throat * t.range(1, 2.6),
					rim_curl: t.range(0, 0.5),
					lobes: merosity,
					lobe_depth: t.range(0.05, 0.4),
					lobe_sharpness: t.range(0.1, 0.9),
					color: colors.main,
					color_throat: colors.throat,
					resolution: small ? 9 : 18
				}
			});
		}
		case 'bilateral':
			return build({
				petals: [
					pair(t.range(50, 70), 0.55, 80),
					pair(t.range(0, 20), 0.5, 80),
					single(270, 0.45, 72, {
						scale: t.range(0.8, 1.3),
						shape: { ...shape, color: colors.accent, color_base: colors.throat }
					})
				],
				sepals,
				pistils: center.pistils,
				petal: shape,
				pistil: { length: 0.4, stigma_radius: 0.14 }
			});
	}
}

function randomInflorescence(t: Tools, pattern: Pattern): InflorescenceParams {
	const common = {
		pattern,
		stem_width: t.range(0.08, 0.15),
		axis_bend: t.chance(0.4) ? t.range(0.05, 0.4) : 0,
		tropism: t.pick([0, 0, 0.3, -0.5, -0.9]),
		age_distribution: t.range(0.5, 0.95),
		leaves: t.chance(0.75)
			? leaves({
					count: t.int(2, 8),
					per_node: t.pick([1, 1, 2]),
					angle: t.range(25, 70),
					shape: { length: t.range(2.5, 6), width: t.range(0.4, 2.4), curl: t.range(-0.5, 0) }
				})
			: null
	};
	switch (pattern) {
		case 'Solitary':
			return inflorescence({
				...common,
				peduncle_length: t.range(6, 11),
				flower_size_top: 1,
				axis_bend: t.range(0, 0.45)
			});
		case 'Umbel': {
			const length = t.range(1.8, 4);
			return inflorescence({
				...common,
				branch_count: t.int(7, 50),
				peduncle_length: t.range(6, 12),
				angle_bottom: t.range(60, 140),
				angle_top: 0,
				branch_length_bottom: length,
				branch_length_top: length * t.range(0.7, 1),
				flower_size_bottom: 0.5,
				flower_size_top: 0.4
			});
		}
		case 'Dichasium':
		case 'Drepanium':
			return inflorescence({
				...common,
				recursion_depth: pattern === 'Dichasium' ? t.int(2, 4) : t.int(4, 7),
				rotation_angle: pattern === 'Dichasium' ? 90 : 0,
				branch_length_bottom: t.range(1.6, 3.2),
				angle_bottom: t.range(25, 50),
				head_length: t.range(0.8, 2)
			});
		default: {
			const gap = t.range(0.15, 0.7);
			const length = t.range(0.3, 2.2);
			return inflorescence({
				...common,
				branch_count: Math.round(t.range(9, 14) / gap ** 0.7),
				peduncle_length: t.range(3, 7),
				internode_bottom: gap,
				internode_top: gap * 0.5,
				angle_bottom: t.range(50, 90),
				angle_top: t.range(15, 40),
				branch_length_bottom: pattern === 'Corymb' ? t.range(1.8, 3.2) : length,
				branch_length_top: pattern === 'Corymb' ? 1 : length * 0.3,
				flower_size_bottom: t.range(0.4, 0.65),
				flower_size_top: t.range(0.2, 0.35)
			});
		}
	}
}

function randomTree(t: Tools, hanging: boolean, flowersEach: number): TreeParams {
	const height = t.range(14, 28);
	const shrub = t.chance(0.25);
	const green = hslToRgb(t.range(0.2, 0.36), t.range(0.3, 0.55), t.range(0.25, 0.42));
	return tree({
		crown: t.pick(['Round', 'Umbrella', 'Umbrella', 'Cone', 'Column', 'Vase'] as const),
		height,
		crown_radius: height * t.range(0.3, 0.55),
		trunk: shrub ? 0.08 : t.range(0.2, 0.5),
		stems: shrub ? t.int(3, 6) : 1,
		density: t.int(220, 700),
		gnarl: t.range(0.15, 0.85),
		tropism: t.range(-0.1, 0.3),
		weeping: t.chance(0.2) ? t.range(0.25, 0.55) : 0,
		trunk_width: height * (shrub ? 0.02 : t.range(0.025, 0.045)),
		bark_color: hslToRgb(t.range(0.03, 0.1), t.range(0.08, 0.35), t.range(0.2, 0.5)),
		blossoms: Math.round(t.range(200, 600) / flowersEach ** 0.65),
		blossom_size: t.range(0.3, 0.45),
		blossom_tropism: hanging ? -0.9 : t.range(-0.2, 0.6),
		leaf_count: t.pick([0, 200, 700]),
		leaf: { length: t.range(0.9, 1.7), width: t.range(0.35, 1), color: green },
		fallen_petals: t.pick([0, 100, 300]),
		seed: t.int(1, 9999)
	});
}

export function randomPlant(rng: Rng = Math.random): PlantParams {
	const t = tools(rng);
	if (t.chance(0.25)) {
		const flowers = [randomFlower(t, true)];
		const pattern = t.pick([null, 'Umbel', 'Raceme'] as const);
		if (!pattern) return { flowers, inflorescence: null, tree: randomTree(t, false, 1) };
		const count = pattern === 'Umbel' ? t.int(3, 5) : t.int(8, 16);
		const length = t.range(0.8, 2);
		const cluster = inflorescence({
			pattern,
			branch_count: count,
			peduncle_length: 0.6,
			internode_bottom: 0.9,
			internode_top: 0.6,
			angle_bottom: 75,
			angle_top: 30,
			branch_length_bottom: length,
			branch_length_top: length * 0.6,
			flower_size_bottom: 0.7,
			flower_size_top: 0.5,
			seed: t.int(1, 9999)
		});
		return { flowers, inflorescence: cluster, tree: randomTree(t, pattern === 'Raceme', count) };
	}
	const pattern = t.pick([
		null,
		null,
		'Solitary',
		'Solitary',
		'Raceme',
		'Spike',
		'Corymb',
		'Umbel',
		'Dichasium',
		'Drepanium'
	] as const);
	const small = pattern !== null && pattern !== 'Solitary';
	return {
		flowers: [randomFlower(t, small)],
		inflorescence: pattern ? { ...randomInflorescence(t, pattern), seed: t.int(1, 9999) } : null,
		tree: null
	};
}

const shiftColor = ([r, g, b]: Color, shift: Color): Color =>
	[r + shift[0], g + shift[1], b + shift[2]].map((c) => Math.min(Math.max(c, 0), 1)) as Color;

/** Small random changes, as between two plants of one species. */
export function varyPlant(params: PlantParams, rng: Rng = Math.random): PlantParams {
	const { range, int } = tools(rng);
	const scale = (x: number, amount = 0.12) => x * range(1 - amount, 1 + amount);
	const shift: Color = [range(-0.1, 0.1), range(-0.1, 0.1), range(-0.1, 0.1)];

	const vary = (p: PetalParams): PetalParams => ({
		...petal(p),
		length: scale(p.length),
		width: scale(p.width),
		curl: p.curl + range(-0.04, 0.04),
		tip_curl: p.tip_curl + range(-0.05, 0.05),
		ruffle_amp: scale(p.ruffle_amp, 0.3),
		color: shiftColor(p.color, shift)
	});
	const varyFlower = (f: FlowerParams): FlowerParams => ({
		...f,
		petal: vary(f.petal),
		tube: f.tube && {
			...f.tube,
			length: scale(f.tube.length),
			mouth_radius: scale(f.tube.mouth_radius),
			color: shiftColor(f.tube.color, shift)
		},
		diagram: {
			...f.diagram,
			petal_whorls: f.diagram.petal_whorls.map((w) => ({
				...w,
				tilt_angle: scale(w.tilt_angle, 0.08),
				shape: w.shape && vary(w.shape)
			})),
			jitter: { ...f.diagram.jitter, seed: int(1, 9999) }
		}
	});
	const { inflorescence: inflo, tree } = params;
	return {
		flowers: params.flowers.map(varyFlower),
		inflorescence: inflo && {
			...inflo,
			seed: int(1, 9999),
			peduncle_length: scale(inflo.peduncle_length),
			branch_count: Math.max(1, Math.round(scale(inflo.branch_count, 0.15))),
			branch_length_bottom: scale(inflo.branch_length_bottom),
			internode_bottom: scale(inflo.internode_bottom),
			axis_bend: inflo.axis_bend + range(-0.04, 0.04),
			rings: inflo.rings.map((r) => ({
				...r,
				count: Math.max(1, Math.round(scale(r.count, 0.15))),
				radius: scale(r.radius, 0.06),
				flower: r.flower && varyFlower(r.flower)
			}))
		},
		tree: tree && {
			...tree,
			seed: int(1, 9999),
			height: scale(tree.height),
			crown_radius: scale(tree.crown_radius)
		}
	};
}
