/** Trees and shrubs: space colonization branches that carry the flowers. */

import { inflorescence, tree, type InflorescenceParams } from '../params';
import { build, fill, hex, ring, type Preset } from './build';
import { singleFlowers } from './flowers';
import { inflorescences } from './inflorescences';

/** A few flowers on long stalks from one bud, as on a cherry twig. */
const cluster = (count: number, length: number, color: string, tropism: number) =>
	inflorescence({
		pattern: 'Umbel',
		branch_count: count,
		peduncle_length: 0.3,
		angle_bottom: 75,
		angle_top: 25,
		branch_length_bottom: length,
		branch_length_top: length,
		flower_size_bottom: 1,
		flower_size_top: 1,
		tropism,
		stem_width: 0.09,
		stem_color: hex(color)
	});

/** A hanging chain of flowers. */
const chain = (p: Partial<InflorescenceParams>) =>
	inflorescence({
		pattern: 'Raceme',
		peduncle_length: 1,
		angle_bottom: 75,
		angle_top: 40,
		stem_width: 0.09,
		irregularity: 0.5,
		...p
	});

const { cherry } = singleFlowers;
/** Nearly white flowers from pink buds. */
const yoshino = {
	...cherry.flower,
	petal: { ...cherry.flower.petal, color: hex('#fdf3f6'), color_base: hex('#f6c3d3') },
	color_bud: hex('#ec7fa6')
};
const pinkCherry = {
	...cherry.flower,
	petal: { ...cherry.flower.petal, color: hex('#f9bccf'), color_base: hex('#ee86a8') },
	color_bud: hex('#dc3f74')
};

/** Flower of the pea family: a banner, and wings that hide the keel. */
const pea = (banner: string, wing: string, eye: string) =>
	build({
		petals: [
			ring(1, 0.5, 60, { offset: 90 }),
			ring(2, 0.45, 40, {
				offset: 240,
				shape: {
					length: 1.5,
					width: 0.9,
					base_width: 0.3,
					cup: 0.4,
					curl: 0.2,
					resolution: 6,
					color: hex(wing)
				}
			})
		],
		sepals: [ring(5, 0.8, 30, { scale: 0.5 })],
		petal: {
			length: 1.9,
			width: 2.1,
			base_width: 0.4,
			tip_sharpness: 0.1,
			tip_width: 0.3,
			notch: 0.08,
			curl: -0.2,
			resolution: 8,
			color: hex(banner),
			color_base: hex(eye),
			base_extent: 0.35
		}
	});

export const trees = {
	cherryTree: {
		name: 'Cherry tree',
		species: 'Prunus × yedoensis',
		group: 'Trees and shrubs',
		flower: yoshino,
		inflorescence: cluster(3, 1.6, '#7c7a45', -0.2),
		tree: tree({
			crown: 'Umbrella',
			height: 24,
			crown_radius: 14,
			trunk: 0.18,
			gnarl: 0.45,
			density: 750,
			trunk_width: 0.95,
			bark_color: hex('#4a3a36'),
			blossoms: 380,
			blossom_size: 0.36,
			leaf_count: 40,
			leaf: { length: 0.9, width: 0.4, color: hex('#8d6b3c') },
			fallen_petals: 350
		})
	},
	weepingCherry: {
		name: 'Weeping cherry',
		species: 'Prunus pendula',
		group: 'Trees and shrubs',
		flower: pinkCherry,
		tree: tree({
			crown: 'Umbrella',
			height: 24,
			crown_radius: 9,
			trunk: 0.45,
			density: 260,
			weeping: 0.6,
			trunk_width: 0.8,
			bark_color: hex('#51413b'),
			blossoms: 800,
			blossom_size: 0.32,
			blossom_tropism: -0.2,
			leaf_count: 0,
			fallen_petals: 250
		})
	},
	magnolia: {
		name: 'Magnolia tree',
		species: 'Magnolia × soulangeana',
		group: 'Trees and shrubs',
		flower: build({
			petals: [ring(3, 0.5, 22), ring(6, 0.65, 46, { offset: 30 })],
			stamens: [fill([0.15, 0.4], [10, 50], { scale: 2.5 })],
			pistils: [ring(1, 0, 0)],
			petal: {
				length: 4,
				width: 2.3,
				base_width: 0.7,
				widest: 0.62,
				tip_sharpness: 0.35,
				curl: 0.22,
				tip_curl: -0.12,
				cup: 0.3,
				resolution: 14,
				color: hex('#fdf3f6'),
				color_base: hex('#d5488c'),
				base_extent: 0.85,
				color_vein: hex('#e79bbd')
			},
			stamen: { filament_length: 0.3, anther_length: 0.35, anther_color: hex('#b0486f') },
			pistil: { length: 1, base_radius: 0.18, tip_radius: 0.08, color: hex('#9bb060') },
			receptacle: { color: hex('#6b5a3a') }
		}),
		tree: tree({
			crown: 'Round',
			height: 20,
			crown_radius: 9.5,
			trunk: 0.12,
			stems: 3,
			density: 420,
			tropism: 0.25,
			trunk_width: 0.55,
			twig_width: 0.07,
			bark_color: hex('#7a6f67'),
			blossoms: 260,
			blossom_size: 0.46,
			blossom_tropism: 0.75,
			bloom: 0.75,
			leaf_count: 20,
			leaf: { length: 1, width: 0.5, color: hex('#94ad5a') },
			fallen_petals: 60
		})
	},
	wisteria: {
		name: 'Wisteria tree',
		species: 'Wisteria sinensis',
		group: 'Trees and shrubs',
		flower: { ...pea('#b9a0ea', '#8a66d6', '#f4ecc0'), color_bud: hex('#8c6bcb') },
		inflorescence: chain({
			branch_count: 44,
			internode_bottom: 0.5,
			internode_top: 0.3,
			branch_length_bottom: 1.1,
			branch_length_top: 0.4,
			flower_size_bottom: 1.0,
			flower_size_top: 0.5,
			stem_color: hex('#7f8f52')
		}),
		tree: tree({
			crown: 'Umbrella',
			height: 20,
			crown_radius: 12,
			trunk: 0.5,
			density: 420,
			gnarl: 0.75,
			trunk_width: 0.8,
			bark_color: hex('#6d5c4c'),
			blossoms: 62,
			blossom_size: 0.42,
			blossom_tropism: -0.95,
			leaf_count: 150,
			leaflets: 11,
			leaf: { length: 0.95, width: 0.36, color: hex('#8aa84f') },
			fallen_petals: 150
		})
	},
	goldenChain: {
		name: 'Golden chain tree',
		species: 'Laburnum anagyroides',
		group: 'Trees and shrubs',
		flower: { ...pea('#fbdc26', '#f6cf1a', '#d9a21a'), color_bud: hex('#cdd05a') },
		inflorescence: chain({
			branch_count: 32,
			internode_bottom: 0.6,
			internode_top: 0.36,
			branch_length_bottom: 1.3,
			branch_length_top: 0.5,
			flower_size_bottom: 1.0,
			flower_size_top: 0.5,
			stem_color: hex('#8fa048')
		}),
		tree: tree({
			crown: 'Vase',
			height: 22,
			crown_radius: 8,
			trunk: 0.28,
			density: 420,
			trunk_width: 0.55,
			bark_color: hex('#5e5a41'),
			blossoms: 110,
			blossom_size: 0.38,
			blossom_tropism: -0.95,
			leaf_count: 420,
			leaflets: 3,
			leaflet_fan: 0.75,
			leaf: { length: 0.95, width: 0.45, color: hex('#5f8f3c') },
			fallen_petals: 100
		})
	},
	jacaranda: {
		name: 'Jacaranda',
		species: 'Jacaranda mimosifolia',
		group: 'Trees and shrubs',
		flower: build({
			tube: {
				length: 2.8,
				base_radius: 0.25,
				throat_radius: 0.6,
				mouth_radius: 1.25,
				rim_curl: 0.25,
				lobes: 5,
				lobe_depth: 0.25,
				resolution: 9,
				color: hex('#7f6bdb'),
				color_throat: hex('#e4dcff')
			},
			sepals: [ring(5, 0.8, 20, { scale: 0.4 })]
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 9,
			peduncle_length: 1,
			internode_bottom: 0.8,
			internode_top: 0.5,
			branch_length_bottom: 1.6,
			branch_length_top: 0.7,
			flower_size_bottom: 0.7,
			flower_size_top: 0.5,
			tropism: -0.25,
			stem_color: hex('#6d6a4a')
		}),
		tree: tree({
			crown: 'Umbrella',
			height: 26,
			crown_radius: 14,
			trunk: 0.35,
			density: 520,
			trunk_width: 0.85,
			bark_color: hex('#5b4f46'),
			blossoms: 125,
			blossom_size: 0.45,
			blossom_tropism: 0.4,
			leaf_count: 150,
			leaflets: 21,
			leaf: { length: 0.42, width: 0.17, color: hex('#6f9a4d') },
			fallen_petals: 0
		})
	},
	hibiscusShrub: {
		name: 'Hibiscus shrub',
		species: 'Hibiscus rosa-sinensis',
		group: 'Trees and shrubs',
		flower: singleFlowers.hibiscus.flower,
		tree: tree({
			height: 15,
			crown_radius: 7.5,
			trunk: 0.08,
			stems: 5,
			density: 480,
			trunk_width: 0.32,
			bark_color: hex('#7d6c55'),
			blossoms: 32,
			blossom_size: 0.42,
			leaf_count: 1500,
			leaf: { length: 1.7, width: 1.05, color: hex('#2f6b2c') },
			fallen_petals: 0
		})
	},
	roseBush: {
		name: 'Rose bush',
		species: 'Rosa hybrida',
		group: 'Trees and shrubs',
		flower: singleFlowers.rose.flower,
		tree: tree({
			height: 13,
			crown_radius: 6.5,
			trunk: 0.05,
			stems: 6,
			density: 360,
			tropism: 0.2,
			trunk_width: 0.24,
			bark_color: hex('#56703a'),
			blossoms: 44,
			blossom_size: 0.38,
			blossom_tropism: 0.35,
			bloom: 0.75,
			leaf_count: 420,
			leaflets: 5,
			leaf: { length: 0.75, width: 0.5, color: hex('#2f5d2b') },
			fallen_petals: 50
		})
	},
	lilacBush: {
		name: 'Lilac bush',
		species: 'Syringa vulgaris',
		group: 'Trees and shrubs',
		flower: inflorescences.lilac.flower,
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 28,
			peduncle_length: 1,
			internode_bottom: 0.32,
			internode_top: 0.14,
			angle_bottom: 80,
			branch_length_bottom: 1.7,
			branch_length_top: 0.3,
			flower_size_bottom: 0.62,
			flower_size_top: 0.42,
			stem_color: hex('#7c8a55')
		}),
		tree: tree({
			height: 16,
			crown_radius: 7,
			trunk: 0.12,
			stems: 4,
			density: 300,
			tropism: 0.25,
			trunk_width: 0.35,
			bark_color: hex('#77695a'),
			blossoms: 52,
			blossom_size: 0.42,
			blossom_tropism: 0.7,
			leaf_count: 900,
			leaf: { length: 1.5, width: 1, widest: 0.3, heart: 0.14, color: hex('#4a7d3a') },
			fallen_petals: 0
		})
	},
	sunflowerTree: {
		name: 'Sunflower tree (imaginary)',
		species: 'Helianthus arborescens fictus',
		group: 'Trees and shrubs',
		flower: build({
			petals: [ring(21, 0.62, 78), ring(21, 0.68, 88, { offset: 8 })],
			stamens: [fill([0, 0.6], [0, 30], { scale: 3 })],
			petal: {
				length: 2.4,
				width: 0.8,
				tip_sharpness: 0.7,
				resolution: 9,
				color: hex('#ffc21a'),
				color_base: hex('#e07b00')
			},
			stamen: {
				filament_length: 0.1,
				anther_length: 0.2,
				anther_width: 0.18,
				segments: 4,
				anther_color: hex('#4a2d17')
			},
			receptacle: { bulge_radius: 1, top_radius: 1.2, height: 0.5, color: hex('#5a3a1c') }
		}),
		tree: tree({
			crown: 'Round',
			height: 24,
			crown_radius: 10,
			trunk: 0.3,
			density: 420,
			gnarl: 0.8,
			trunk_width: 1.1,
			bark_color: hex('#5c4632'),
			blossoms: 150,
			blossom_size: 0.42,
			leaf_count: 800,
			leaf: { length: 1.7, width: 1.1, widest: 0.35, color: hex('#4c7f33') },
			fallen_petals: 60
		})
	}
} satisfies Record<string, Preset>;
