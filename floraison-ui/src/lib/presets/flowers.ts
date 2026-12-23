/** Single-flower presets. */

import { inflorescence, leaves } from '../params';
import { build, fill, hex, pair, ring, single, spiral, type Preset } from './build';

/** A short stalk that turns the face of the flower to the viewer. */
const nodding = (
	bend: number,
	stem: string,
	length = 4,
	leaf: Parameters<typeof leaves>[0] | null = null,
	stem_width = 0.12
) =>
	inflorescence({
		pattern: 'Solitary',
		peduncle_length: length,
		flower_size_top: 1,
		axis_bend: bend,
		stem_width,
		stem_color: hex(stem),
		leaves: leaf && leaves(leaf)
	});

const center = [ring(1, 0, 0)];

export const singleFlowers = {
	lily: {
		name: 'Lily',
		species: 'Lilium regale',
		group: 'Single flowers',
		flower: build({
			// Three outer tepals and three wider inner ones.
			petals: [ring(3, 0.62, 38, { offset: 30, scale: 1.05 }), ring(3, 0.72, 40, { offset: 90 })],
			stamens: [ring(6, 0.3, 24)],
			pistils: center,
			petal: {
				length: 3.6,
				width: 1.35,
				base_width: 0.4,
				widest: 0.55,
				tip_sharpness: 0.75,
				curl: -0.1,
				tip_curl: -0.42,
				cup: 0.14,
				crease: 0.15,
				ruffle_freq: 2,
				ruffle_amp: 0.05,
				color: hex('#fdf6f2'),
				color_base: hex('#e9d873'),
				color_vein: hex('#f0b9c8'),
				resolution: 18
			},
			stamen: {
				filament_length: 2.6,
				curl: -0.08,
				anther_length: 0.6,
				anther_width: 0.14,
				anther_angle: 80,
				color: hex('#e6edc0'),
				anther_color: hex('#b5541c')
			},
			pistil: { length: 3.1, stigma_radius: 0.08, stigma_lobes: 3 }
		}),
		inflorescence: nodding(
			0.34,
			'#5d8a45',
			9,
			{
				petiole: 0,
				count: 16,
				start: 0.05,
				end: 0.8,
				angle: 62,
				top_scale: 0.6,
				shape: { length: 3.2, width: 0.42, base_width: 0.3, curl: -0.25 }
			},
			0.13
		)
	},
	tulip: {
		name: 'Tulip',
		species: 'Tulipa gesneriana',
		group: 'Single flowers',
		flower: build({
			petals: [ring(3, 0.6, 42, { offset: 60 }), ring(3, 0.72, 46, { scale: 1.04 })],
			stamens: [ring(6, 0.35, 14)],
			pistils: center,
			petal: {
				length: 3.3,
				width: 2.3,
				base_width: 0.9,
				widest: 0.45,
				tip_sharpness: 0.45,
				curl: 0.3,
				tip_curl: -0.06,
				cup: 0.34,
				color: hex('#ea2c48'),
				color_base: hex('#f2d14e'),
				color_edge: hex('#f4566a'),
				resolution: 18
			},
			stamen: {
				filament_length: 0.8,
				filament_radius: 0.06,
				anther_length: 0.65,
				anther_width: 0.16,
				anther_color: hex('#2b1f33')
			},
			pistil: {
				length: 1.3,
				base_radius: 0.17,
				tip_radius: 0.14,
				stigma_radius: 0.15,
				stigma_lobes: 3
			}
		}),
		inflorescence: inflorescence({
			pattern: 'Solitary',
			peduncle_length: 7.5,
			flower_size_top: 1,
			axis_bend: 0.06,
			stem_width: 0.14,
			leaves: leaves({
				petiole: 0,
				count: 3,
				start: 0,
				end: 0.22,
				angle: 22,
				top_scale: 0.7,
				shape: {
					length: 7,
					width: 1.7,
					base_width: 0.8,
					curl: -0.22,
					cup: 0.25,
					ruffle_freq: 1.5,
					ruffle_amp: 0.12,
					color: hex('#5d8a5c')
				}
			})
		})
	},
	rose: {
		name: 'Rose',
		species: 'Rosa × hybrida',
		group: 'Single flowers',
		flower: build({
			// The bend of the petals opens from the heart to the edge.
			petals: [
				spiral(7, [0.03, 0.2], [0, 6], {
					innerScale: 0.8,
					scale: 1.08,
					shape: {
						length: 2.5,
						width: 1.7,
						base_width: 1,
						widest: 0.6,
						tip_sharpness: 0.1,
						curl: 0.07,
						tip_curl: -0.12,
						cup: 0.62,
						color: hex('#c2183c'),
						color_base: hex('#8f0f2c')
					}
				}),
				spiral(13, [0.26, 0.6], [12, 92], { innerScale: 1, scale: 1.12 })
			],
			sepals: [ring(5, 0.75, 110)],
			petal: {
				length: 2.4,
				width: 2.6,
				base_width: 1,
				widest: 0.62,
				tip_sharpness: 0.22,
				curl: 0.2,
				tip_curl: -0.55,
				cup: 0.22,
				ruffle_freq: 1.5,
				ruffle_amp: 0.06,
				color: hex('#d2264a'),
				color_base: hex('#9c1232')
			},
			sepal: { length: 1.8, width: 0.55, curl: -0.2 },
			receptacle: { top_radius: 0.36, bulge_radius: 0.42, height: 0.7 },
			jitter: { angle: 7, size: 0.06, position: 0.01 }
		}),
		inflorescence: nodding(
			0.12,
			'#4d7a3c',
			8,
			{
				petiole: 0.7,
				leaflets: 5,
				count: 5,
				start: 0.12,
				end: 0.72,
				angle: 55,
				top_scale: 0.7,
				shape: {
					length: 1.7,
					width: 1.15,
					base_width: 0.2,
					widest: 0.42,
					tip_sharpness: 0.75,
					color: hex('#2f6433')
				}
			},
			0.13
		)
	},
	poppy: {
		name: 'Poppy',
		species: 'Papaver rhoeas',
		group: 'Single flowers',
		flower: build({
			petals: [ring(2, 0.5, 74), ring(2, 0.6, 80, { offset: 90, scale: 1.1 })],
			stamens: [spiral(70, [0.25, 0.5], [18, 55])],
			pistils: center,
			petal: {
				length: 2.75,
				width: 3.9,
				base_width: 0.8,
				widest: 0.62,
				tip_sharpness: 0,
				tip_width: 0.35,
				curl: 0.08,
				cup: 0.2,
				ruffle_freq: 2.5,
				ruffle_amp: 0.1,
				color: hex('#e42d1a'),
				color_base: hex('#1d1016'),
				base_extent: 0.26,
				resolution: 24
			},
			stamen: {
				filament_length: 0.8,
				filament_radius: 0.014,
				anther_length: 0.13,
				anther_width: 0.08,
				segments: 4,
				color: hex('#2b1a2a'),
				anther_color: hex('#241b2e')
			},
			pistil: {
				length: 0.75,
				ovary_radius: 0.3,
				ovary_length: 0.8,
				base_radius: 0.2,
				tip_radius: 0.28,
				stigma_radius: 0.31,
				stigma_lobes: 1,
				color: hex('#a9bd7e'),
				stigma_color: hex('#6f7f4a')
			},
			jitter: { angle: 5, size: 0.08 }
		}),
		inflorescence: nodding(
			0.3,
			'#6d8f4e',
			9,
			{
				petiole: 0.5,
				leaflets: 11,
				count: 5,
				start: 0.02,
				end: 0.4,
				angle: 48,
				top_scale: 0.6,
				shape: { length: 1.3, width: 0.38, base_width: 0.2, color: hex('#6a9350') }
			},
			0.08
		)
	},
	hibiscus: {
		name: 'Hibiscus',
		species: 'Hibiscus rosa-sinensis',
		group: 'Single flowers',
		flower: build({
			petals: [ring(5, 0.6, 66)],
			sepals: [ring(5, 0.75, 35, { offset: 36 })],
			// The stamens grow from a column around the style.
			stamens: [spiral(60, [0.04, 0.42], [40, 85])],
			pistils: center,
			petal: {
				length: 3.8,
				width: 2.9,
				base_width: 0.6,
				widest: 0.68,
				tip_sharpness: 0.05,
				tip_width: 0.3,
				tip_curl: -0.22,
				cup: 0.12,
				lateral_curve: 0.08,
				ruffle_freq: 2.2,
				ruffle_amp: 0.1,
				color: hex('#ee3f6e'),
				color_base: hex('#8a0c34'),
				base_extent: 0.38,
				color_vein: hex('#e23a68'),
				resolution: 24
			},
			receptacle: {
				height: 3.9,
				base_radius: 0.18,
				bulge_radius: 0.12,
				top_radius: 0.07,
				dome: 0.03,
				color: hex('#e8a5a5')
			},
			stamen: {
				filament_length: 0.32,
				filament_radius: 0.012,
				anther_length: 0.1,
				anther_width: 0.1,
				segments: 4,
				color: hex('#f4c9c2'),
				anther_color: hex('#f2c230')
			},
			pistil: {
				length: 0.7,
				base_radius: 0.04,
				tip_radius: 0.03,
				stigma_radius: 0.08,
				stigma_lobes: 5,
				color: hex('#e8a5a5'),
				stigma_color: hex('#c9143f')
			},
			sepal: { length: 1.6, width: 0.7 }
		}),
		inflorescence: nodding(
			0.4,
			'#6d7a45',
			5,
			{
				petiole: 0.35,
				count: 5,
				start: 0.1,
				end: 0.75,
				angle: 60,
				shape: { length: 3.6, width: 2.3, base_width: 0.3, widest: 0.38, color: hex('#2f6b2c') }
			},
			0.13
		)
	},
	anemone: {
		name: 'Anemone',
		species: 'Anemone coronaria',
		group: 'Single flowers',
		flower: build({
			petals: [ring(5, 0.55, 68), ring(5, 0.68, 78, { offset: 36, scale: 1.08 })],
			stamens: [spiral(90, [0.3, 0.52], [22, 66])],
			pistils: [fill([0, 0.28], [0, 25])],
			petal: {
				length: 2.7,
				width: 1.75,
				base_width: 0.45,
				widest: 0.6,
				tip_sharpness: 0.1,
				curl: 0.18,
				cup: 0.16,
				color: hex('#4b49b8'),
				color_base: hex('#f2f0fb'),
				base_extent: 0.36
			},
			receptacle: { top_radius: 0.45, bulge_radius: 0.46, dome: 0.3, color: hex('#1c1a2b') },
			stamen: {
				filament_length: 0.75,
				filament_radius: 0.014,
				anther_length: 0.13,
				anther_width: 0.09,
				segments: 4,
				color: hex('#332f55'),
				anther_color: hex('#17142a')
			},
			pistil: {
				length: 0.18,
				base_radius: 0.04,
				tip_radius: 0.03,
				stigma_radius: 0.045,
				segments: 4,
				color: hex('#1c1a2b'),
				stigma_color: hex('#2a2740')
			}
		}),
		inflorescence: nodding(
			0.24,
			'#6f8a52',
			7,
			{
				// The involucre: a whorl of divided leaves below the flower.
				petiole: 0.12,
				leaflets: 7,
				leaflet_fan: 0.9,
				count: 6,
				per_node: 3,
				start: 0.05,
				end: 0.68,
				angle: 58,
				rotation_angle: 60,
				top_scale: 0.75,
				shape: {
					length: 1.9,
					width: 0.42,
					base_width: 0.12,
					tip_sharpness: 1,
					color: hex('#5f8f45')
				}
			},
			0.11
		)
	},
	cosmos: {
		name: 'Cosmos',
		species: 'Cosmos bipinnatus',
		group: 'Heads',
		flower: build({
			petals: [ring(8, 0.62, 84)],
			stamens: [fill([0, 0.52], [0, 25])],
			sepals: [ring(8, 0.8, 100, { offset: 22 })],
			petal: {
				length: 2.7,
				width: 1.75,
				base_width: 0.3,
				widest: 0.66,
				tip_sharpness: 0,
				tip_width: 0.55,
				fringe: 0.05,
				crease: 0.08,
				ruffle_freq: 1.5,
				ruffle_amp: 0.05,
				color: hex('#e58bc0'),
				color_base: hex('#b23c86'),
				color_vein: hex('#d873b0'),
				resolution: 18
			},
			receptacle: { top_radius: 0.42, bulge_radius: 0.42, height: 0.4, dome: 0.12 },
			stamen: {
				filament_length: 0.2,
				filament_radius: 0.035,
				anther_length: 0.14,
				anther_width: 0.1,
				segments: 4,
				color: hex('#d9a520'),
				anther_color: hex('#f3c52e')
			},
			jitter: { angle: 3 }
		}),
		inflorescence: nodding(
			0.32,
			'#6a9148',
			9,
			{
				petiole: 0.6,
				leaflets: 15,
				count: 8,
				per_node: 2,
				start: 0.05,
				end: 0.75,
				angle: 45,
				rotation_angle: 90,
				top_scale: 0.7,
				shape: { length: 1.5, width: 0.11, base_width: 0.07, widest: 0.4, resolution: 5 }
			},
			0.08
		)
	},
	cherry: {
		name: 'Cherry blossom',
		species: 'Prunus serrulata',
		group: 'Single flowers',
		flower: build({
			petals: [ring(5, 0.4, 78)],
			sepals: [ring(5, 0.75, 95, { offset: 36 })],
			stamens: [spiral(24, [0.12, 0.32], [12, 52])],
			pistils: center,
			petal: {
				length: 1.9,
				width: 1.65,
				base_width: 0.28,
				widest: 0.58,
				tip_sharpness: 0.05,
				tip_width: 0.42,
				notch: 0.22,
				curl: 0.06,
				cup: 0.16,
				color: hex('#fbdbe6'),
				color_base: hex('#e88aa9'),
				base_extent: 0.3,
				resolution: 18
			},
			sepal: { length: 1, width: 0.4, color: hex('#8d4a4c') },
			receptacle: {
				height: 0.6,
				base_radius: 0.07,
				bulge_radius: 0.17,
				top_radius: 0.15,
				bulge_position: 0.8,
				dome: 0,
				color: hex('#a8736a')
			},
			stamen: {
				filament_length: 0.95,
				filament_radius: 0.013,
				anther_length: 0.09,
				anther_width: 0.07,
				segments: 4,
				color: hex('#fbe6ee'),
				anther_color: hex('#eab13c')
			},
			pistil: { length: 1, base_radius: 0.03, tip_radius: 0.025, stigma_radius: 0.05 },
			jitter: { angle: 4, size: 0.06 }
		}),
		inflorescence: nodding(0.36, '#8a7a45', 3.5, null, 0.06)
	},
	lotus: {
		name: 'Sacred lotus',
		species: 'Nelumbo nucifera',
		group: 'Single flowers',
		flower: build({
			petals: [spiral(17, [0.62, 0.88], [30, 88], { innerScale: 0.82, scale: 1.08 })],
			stamens: [spiral(90, [0.32, 0.39], [6, 24])],
			// The carpels sit in the flat top of a wide receptacle.
			pistils: [spiral(16, [0, 0.27], [0, 0])],
			petal: {
				length: 3.5,
				width: 2.35,
				base_width: 0.5,
				widest: 0.52,
				tip_sharpness: 0.6,
				curl: 0.24,
				cup: 0.42,
				color: hex('#fbd9e4'),
				color_base: hex('#fdf6e6'),
				color_edge: hex('#e56a9a'),
				resolution: 16
			},
			receptacle: {
				height: 1.15,
				base_radius: 0.2,
				bulge_radius: 0.35,
				top_radius: 0.72,
				bulge_position: 0.75,
				dome: 0.02,
				color: hex('#e6d65c')
			},
			stamen: {
				filament_length: 0.65,
				filament_radius: 0.016,
				anther_length: 0.22,
				anther_width: 0.05,
				segments: 4,
				color: hex('#fbf2cf'),
				anther_color: hex('#f0c23e')
			},
			pistil: {
				length: 0.05,
				base_radius: 0.05,
				tip_radius: 0.05,
				stigma_radius: 0.05,
				segments: 6,
				stigma_color: hex('#9aa83a')
			},
			jitter: { angle: 3, size: 0.05 }
		}),
		inflorescence: nodding(0.08, '#7c9a55', 7, null, 0.15)
	},
	passionflower: {
		name: 'Passion flower',
		species: 'Passiflora caerulea',
		group: 'Single flowers',
		flower: build({
			petals: [
				ring(5, 0.6, 88),
				...[
					{ radius: 0.5, tilt: 84, length: 1.65 },
					{ radius: 0.46, tilt: 76, length: 1.5 }
				].map(({ radius, tilt, length }, i) =>
					ring(38, radius, tilt, {
						offset: 4.7 * i,
						shape: {
							length,
							width: 0.09,
							base_width: 0.09,
							tip_sharpness: 0.2,
							curl: 0.06,
							color: hex('#f4f2fa'),
							color_base: hex('#3d1546'),
							base_extent: 0.42,
							color_edge: hex('#4d62d8'),
							resolution: 8
						}
					})
				)
			],
			sepals: [ring(5, 0.7, 92, { offset: 36 })],
			stamens: [ring(5, 0.12, 82)],
			pistils: [ring(3, 0.02, 60, { offset: 20 })],
			petal: {
				length: 2.8,
				width: 1.05,
				base_width: 0.6,
				widest: 0.5,
				tip_sharpness: 0.35,
				cup: 0.12,
				color: hex('#eef0e4')
			},
			sepal: {
				length: 2.9,
				width: 1.05,
				base_width: 0.65,
				widest: 0.5,
				tip_sharpness: 0.35,
				cup: 0.12,
				resolution: 14,
				color: hex('#dfe9cf')
			},
			receptacle: {
				height: 1.1,
				base_radius: 0.5,
				bulge_radius: 0.25,
				top_radius: 0.12,
				bulge_position: 0.35,
				color: hex('#b9cf7c')
			},
			stamen: {
				filament_length: 0.85,
				filament_radius: 0.05,
				anther_length: 0.75,
				anther_width: 0.26,
				anther_angle: 90,
				color: hex('#b9cf7c'),
				anther_color: hex('#d8c94e')
			},
			pistil: {
				length: 0.95,
				curl: -0.15,
				base_radius: 0.07,
				tip_radius: 0.05,
				stigma_radius: 0.17,
				color: hex('#6b3350'),
				stigma_color: hex('#59284a')
			}
		}),
		inflorescence: nodding(
			0.5,
			'#6f9148',
			5,
			{
				petiole: 0.5,
				leaflets: 5,
				leaflet_fan: 1,
				count: 3,
				start: 0.1,
				end: 0.6,
				angle: 70,
				top_scale: 0.8,
				shape: {
					length: 2.6,
					width: 0.85,
					base_width: 0.35,
					tip_sharpness: 0.5,
					color: hex('#4a7f3a')
				}
			},
			0.09
		)
	},
	carnation: {
		name: 'Carnation',
		species: 'Dianthus caryophyllus',
		group: 'Single flowers',
		flower: build({
			petals: [spiral(38, [0.01, 0.17], [3, 80], { innerScale: 0.85, scale: 1 })],
			sepals: [ring(5, 0.26, 4)],
			petal: {
				length: 2.6,
				width: 1.9,
				base_width: 0.2,
				widest: 0.85,
				tip_sharpness: 0,
				tip_width: 0.8,
				fringe: 0.07,
				curl: 0.06,
				ruffle_freq: 1.5,
				ruffle_amp: 0.11,
				color: hex('#f0708f'),
				color_edge: hex('#fbc4cd'),
				resolution: 26
			},
			sepal: { length: 1, width: 0.55, base_width: 0.45, cup: 0.3, color: hex('#7fa07a') },
			// The long calyx tube holds the petals together.
			receptacle: {
				height: 1.9,
				base_radius: 0.24,
				top_radius: 0.4,
				bulge_radius: 0.44,
				dome: 0.3,
				color: hex('#7fa07a')
			},
			jitter: { angle: 9, size: 0.06 }
		}),
		inflorescence: nodding(
			0.2,
			'#7fa07a',
			8,
			{
				petiole: 0,
				count: 8,
				per_node: 2,
				start: 0.05,
				end: 0.75,
				angle: 32,
				rotation_angle: 90,
				top_scale: 0.6,
				shape: { length: 3.4, width: 0.3, base_width: 0.26, curl: -0.4, color: hex('#86a884') }
			},
			0.11
		)
	},

	daisy: {
		name: 'Daisy',
		species: 'Leucanthemum vulgare',
		group: 'Heads',
		flower: build({
			petals: [ring(21, 0.6, 84), ring(13, 0.64, 92, { offset: 9 })],
			stamens: [fill([0, 0.55], [0, 40])],
			sepals: [ring(13, 0.85, 95)],
			petal: {
				length: 2.4,
				width: 0.62,
				base_width: 0.24,
				widest: 0.6,
				tip_sharpness: 0,
				tip_width: 0.35,
				crease: 0.12,
				tip_curl: -0.06,
				color: hex('#fdfdfa'),
				resolution: 10
			},
			sepal: { length: 0.8, width: 0.3 },
			receptacle: {
				height: 0.35,
				base_radius: 0.15,
				bulge_radius: 0.6,
				top_radius: 0.7,
				dome: 0.24
			},
			stamen: {
				filament_length: 0.08,
				filament_radius: 0.03,
				anther_length: 0.13,
				anther_width: 0.085,
				segments: 4,
				color: hex('#e0a81a'),
				anther_color: hex('#f5c62c')
			},
			jitter: { angle: 3, size: 0.06 }
		}),
		inflorescence: nodding(
			0.26,
			'#5f8a42',
			8.5,
			{
				petiole: 0.3,
				count: 7,
				start: 0.02,
				end: 0.6,
				angle: 42,
				top_scale: 0.4,
				shape: {
					length: 2.6,
					width: 0.65,
					base_width: 0.15,
					widest: 0.7,
					tip_sharpness: 0.2,
					ruffle_freq: 6,
					ruffle_amp: 0.08
				}
			},
			0.09
		)
	},
	sunflower: {
		name: 'Sunflower',
		species: 'Helianthus annuus',
		group: 'Heads',
		flower: build({
			petals: [ring(21, 0.68, 74), ring(21, 0.72, 88, { offset: 8.5, scale: 1.06 })],
			stamens: [fill([0, 0.42], [0, 8], { scale: 0.75 }), fill([0.42, 0.66], [10, 35])],
			sepals: [ring(16, 0.78, 100)],
			petal: {
				length: 3.4,
				width: 0.95,
				base_width: 0.4,
				widest: 0.45,
				tip_sharpness: 0.8,
				crease: 0.2,
				tip_curl: 0.05,
				color: hex('#f8c118'),
				color_base: hex('#e58a10'),
				resolution: 12
			},
			sepal: { length: 2, width: 0.9 },
			receptacle: {
				height: 0.6,
				base_radius: 0.3,
				bulge_radius: 1.6,
				top_radius: 1.7,
				bulge_position: 0.8,
				dome: 0.16,
				segments: 28,
				color: hex('#4a3a16')
			},
			stamen: {
				filament_length: 0.12,
				filament_radius: 0.04,
				anther_length: 0.24,
				anther_width: 0.15,
				segments: 4,
				color: hex('#5a3413'),
				anther_color: hex('#6d3f12')
			},
			jitter: { angle: 4, size: 0.08 }
		}),
		inflorescence: inflorescence({
			pattern: 'Solitary',
			peduncle_length: 14,
			flower_size_top: 1,
			axis_bend: 0.3,
			stem_width: 0.3,
			leaves: leaves({
				petiole: 0.45,
				count: 7,
				start: 0.1,
				end: 0.72,
				angle: 62,
				top_scale: 0.7,
				shape: {
					length: 4.6,
					width: 4.1,
					heart: 0.14,
					base_width: 0.3,
					widest: 0.27,
					tip_sharpness: 0.95,
					curl: -0.25,
					crease: 0.2,
					color_vein: hex('#7da356')
				}
			})
		})
	},
	dahlia: {
		name: 'Dahlia',
		species: 'Dahlia pinnata',
		group: 'Heads',
		flower: build({
			petals: [spiral(120, [0, 0.62], [0, 118], { innerScale: 0.3, scale: 1.1 })],
			sepals: [ring(8, 0.8, 100)],
			petal: {
				length: 2.4,
				width: 1.05,
				base_width: 0.35,
				widest: 0.58,
				tip_sharpness: 0.32,
				cup: 0.56,
				curl: 0.08,
				color: hex('#d92d78'),
				color_base: hex('#a01256'),
				color_edge: hex('#f9b9d2'),
				resolution: 9
			},
			receptacle: { height: 0.5, bulge_radius: 0.6, top_radius: 0.6, dome: 0.65 }
		}),
		inflorescence: nodding(
			0.2,
			'#5a7f45',
			8,
			{
				petiole: 0.5,
				leaflets: 5,
				count: 6,
				per_node: 2,
				start: 0.1,
				end: 0.7,
				angle: 58,
				rotation_angle: 90,
				top_scale: 0.7,
				shape: { length: 2.2, width: 1.2, base_width: 0.25, widest: 0.4, color: hex('#3f6f38') }
			},
			0.13
		)
	},
	echinacea: {
		name: 'Coneflower',
		species: 'Echinacea purpurea',
		group: 'Heads',
		flower: build({
			petals: [ring(16, 0.74, 126)],
			stamens: [fill([0, 0.68], [0, 80])],
			sepals: [ring(10, 0.85, 110)],
			petal: {
				length: 2.9,
				width: 0.72,
				base_width: 0.3,
				widest: 0.55,
				tip_sharpness: 0,
				tip_width: 0.45,
				notch: 0.03,
				crease: 0.15,
				tip_curl: 0.06,
				color: hex('#d06aa8'),
				color_base: hex('#a8417f'),
				resolution: 12
			},
			sepal: { length: 0.7, width: 0.3 },
			receptacle: {
				height: 0.35,
				base_radius: 0.15,
				bulge_radius: 0.75,
				top_radius: 0.8,
				dome: 0.95,
				color: hex('#6b3a1c')
			},
			stamen: {
				filament_length: 0.24,
				filament_radius: 0.028,
				anther_length: 0.24,
				anther_width: 0.085,
				segments: 4,
				color: hex('#4a2a17'),
				anther_color: hex('#d9581f')
			},
			jitter: { angle: 4, size: 0.06 }
		}),
		inflorescence: nodding(
			0.06,
			'#5f7f45',
			9,
			{
				petiole: 0.3,
				count: 7,
				start: 0.03,
				end: 0.7,
				angle: 48,
				top_scale: 0.5,
				shape: { length: 3.6, width: 1.2, base_width: 0.2, widest: 0.32 }
			},
			0.13
		)
	},
	cornflower: {
		name: 'Cornflower',
		species: 'Centaurea cyanus',
		group: 'Heads',
		flower: build({
			petals: [
				ring(10, 0.42, 66, {
					shape: {
						length: 2.6,
						width: 1.75,
						base_width: 0.12,
						widest: 0.92,
						tip_sharpness: 0,
						tip_width: 0.9,
						fringe: 0.4,
						cup: 0.5,
						color: hex('#3d62e0'),
						color_base: hex('#7c5ad0'),
						resolution: 18
					}
				}),
				spiral(30, [0.02, 0.34], [4, 48], {
					shape: {
						length: 1.3,
						width: 0.3,
						base_width: 0.1,
						widest: 0.8,
						tip_sharpness: 0,
						tip_width: 0.8,
						fringe: 0.25,
						cup: 0.4,
						color: hex('#5a3fc0'),
						resolution: 7
					}
				})
			],
			// Scales of the involucre.
			sepals: [spiral(30, [0.5, 0.95], [4, 18], { innerScale: 1.2, scale: 0.6 })],
			sepal: {
				length: 0.62,
				width: 0.46,
				base_width: 0.38,
				tip_sharpness: 0.9,
				cup: 0.3,
				color_edge: hex('#5b3d2a'),
				resolution: 6
			},
			receptacle: { height: 1.2, bulge_radius: 0.75, top_radius: 0.3, bulge_position: 0.45 },
			jitter: { angle: 7, size: 0.08 }
		}),
		inflorescence: nodding(
			0.2,
			'#8aa07a',
			8.5,
			{
				petiole: 0,
				count: 10,
				start: 0.03,
				end: 0.85,
				angle: 34,
				top_scale: 0.5,
				shape: { length: 3.2, width: 0.26, base_width: 0.16, curl: -0.18, color: hex('#8fa888') }
			},
			0.08
		)
	},

	daffodil: {
		name: 'Daffodil',
		species: 'Narcissus pseudonarcissus',
		group: 'Bells and trumpets',
		flower: build({
			petals: [ring(3, 0.55, 82), ring(3, 0.6, 87, { offset: 60 })],
			stamens: [ring(6, 0.18, 6)],
			pistils: center,
			petal: {
				length: 2.6,
				width: 1.6,
				base_width: 0.5,
				widest: 0.45,
				tip_sharpness: 0.65,
				twist: 14,
				cup: 0.1,
				curl: 0.06,
				color: hex('#fbdc3a')
			},
			// The crown.
			tube: {
				radius: 0.35,
				length: 2,
				base_radius: 0.32,
				throat_radius: 0.62,
				mouth_radius: 0.95,
				rim_curl: 0.12,
				lobes: 6,
				lobe_depth: 0.05,
				ruffle_freq: 18,
				ruffle_amp: 0.08,
				color: hex('#f5a81c'),
				color_throat: hex('#f7c22e'),
				resolution: 16
			},
			stamen: { filament_length: 1.1, anther_length: 0.4 },
			pistil: { length: 1.6, stigma_lobes: 3, stigma_radius: 0.08 }
		}),
		inflorescence: inflorescence({
			pattern: 'Solitary',
			peduncle_length: 10,
			flower_size_top: 1,
			axis_bend: 0.42,
			stem_width: 0.13,
			leaves: leaves({
				petiole: 0,
				count: 5,
				start: 0,
				end: 0.03,
				angle: 10,
				top_scale: 0.85,
				shape: { length: 8, width: 0.6, base_width: 0.45, curl: -0.08, color: hex('#5f8f63') }
			})
		})
	},
	bellflower: {
		name: 'Bellflower',
		species: 'Campanula medium',
		group: 'Bells and trumpets',
		flower: build({
			sepals: [ring(5, 0.75, 45, { offset: 36 })],
			stamens: [ring(5, 0.2, 5)],
			pistils: center,
			tube: {
				length: 3,
				base_radius: 0.35,
				throat_radius: 0.95,
				mouth_radius: 1.3,
				rim_curl: 0.55,
				lobes: 5,
				lobe_depth: 0.18,
				lobe_sharpness: 0.65,
				color: hex('#6f4fc8'),
				color_throat: hex('#9a86e4'),
				throat_extent: 0.5,
				color_inside: hex('#b9a8ee'),
				resolution: 14
			},
			sepal: { length: 1.3, width: 0.5 },
			stamen: { filament_length: 0.8, anther_length: 0.4 },
			pistil: { length: 2.4, stigma_lobes: 3, stigma_radius: 0.07, color: hex('#ece8f7') }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 13,
			peduncle_length: 4,
			internode_bottom: 0.95,
			internode_top: 0.5,
			angle_bottom: 78,
			angle_top: 25,
			branch_length_bottom: 1.1,
			branch_length_top: 0.35,
			flower_size_bottom: 0.72,
			flower_size_top: 0.4,
			tropism: -0.12,
			age_distribution: 0.68,
			stem_width: 0.15,
			leaves: leaves({
				petiole: 0.1,
				count: 12,
				start: 0.02,
				end: 0.75,
				angle: 55,
				top_scale: 0.45,
				shape: { length: 3.4, width: 1, base_width: 0.3 }
			})
		})
	},
	morningGlory: {
		name: 'Morning glory',
		species: 'Ipomoea tricolor',
		group: 'Bells and trumpets',
		flower: build({
			sepals: [ring(5, 0.75, 14)],
			stamens: [ring(5, 0.1, 5)],
			pistils: center,
			tube: {
				length: 3.4,
				base_radius: 0.2,
				throat_radius: 0.42,
				mouth_radius: 2.7,
				rim_curl: 0.16,
				lobes: 5,
				lobe_depth: 0.035,
				lobe_sharpness: 0.6,
				color: hex('#3f74ea'),
				color_throat: hex('#fffbe0'),
				throat_extent: 0.62,
				color_star: hex('#7f9cf2'),
				resolution: 22
			},
			stamen: { filament_length: 1.9, anther_length: 0.18, color: hex('#ffffff') },
			pistil: { length: 2.1, stigma_radius: 0.1, color: hex('#ffffff') }
		}),
		inflorescence: nodding(
			0.42,
			'#6f8f4a',
			6,
			{
				petiole: 0.7,
				count: 4,
				start: 0.05,
				end: 0.75,
				angle: 75,
				top_scale: 0.75,
				shape: {
					length: 3,
					width: 2.9,
					heart: 0.24,
					base_width: 0.5,
					widest: 0.26,
					tip_sharpness: 0.85,
					crease: 0.2,
					color: hex('#5f9a45')
				}
			},
			0.08
		)
	},
	snowdrop: {
		name: 'Snowdrop',
		species: 'Galanthus nivalis',
		group: 'Bells and trumpets',
		flower: build({
			petals: [
				ring(3, 0.6, 36, { offset: 90 }),
				ring(3, 0.45, 12, {
					offset: 30,
					shape: {
						length: 1.25,
						width: 0.95,
						base_width: 0.4,
						widest: 0.65,
						tip_sharpness: 0,
						tip_width: 0.5,
						notch: 0.2,
						cup: 0.36,
						color: hex('#fdfffb'),
						color_edge: hex('#3f8f36')
					}
				})
			],
			stamens: [ring(6, 0.2, 5)],
			petal: {
				length: 2.4,
				width: 1.25,
				base_width: 0.28,
				widest: 0.62,
				tip_sharpness: 0.3,
				curl: 0.14,
				cup: 0.24,
				color: hex('#fcfefb')
			},
			stamen: { filament_length: 0.3, anther_length: 0.5 },
			receptacle: { height: 0.8, bulge_radius: 0.34, top_radius: 0.2, color: hex('#5c8f45') }
		}),
		inflorescence: inflorescence({
			pattern: 'Solitary',
			peduncle_length: 8,
			flower_size_top: 1,
			axis_bend: 0.95,
			stem_width: 0.09,
			leaves: leaves({
				petiole: 0,
				count: 2,
				start: 0,
				end: 0.02,
				angle: 14,
				rotation_angle: 180,
				top_scale: 0.9,
				shape: { length: 5, width: 0.55, base_width: 0.4, curl: -0.12, color: hex('#6d9a78') }
			})
		})
	},
	calla: {
		name: 'Calla lily',
		species: 'Zantedeschia aethiopica',
		group: 'Bells and trumpets',
		flower: build({
			// A spadix (many flowers on a thick stalk) in one large spathe. The
			// spathe is a funnel that is open on one side and has one tip.
			stamens: [fill([0, 0.8], [5, 88])],
			tube: {
				radius: 0.93,
				length: 5.6,
				base_radius: 0.42,
				throat_radius: 0.8,
				mouth_radius: 3,
				rim_curl: 0.38,
				lobes: 1,
				lobe_depth: 0.42,
				lobe_sharpness: 1,
				color: hex('#fdfcf5'),
				color_throat: hex('#c3d28a'),
				throat_extent: 0.28,
				color_inside: hex('#fdfbe9'),
				resolution: 24
			},
			receptacle: {
				height: 3.7,
				base_radius: 0.24,
				bulge_radius: 0.26,
				top_radius: 0.17,
				dome: 0.2,
				color: hex('#eab024')
			},
			stamen: {
				filament_length: 0.02,
				filament_radius: 0.03,
				anther_length: 0.09,
				anther_width: 0.1,
				segments: 4,
				color: hex('#eab42a'),
				anther_color: hex('#f6ca3e')
			}
		}),
		inflorescence: inflorescence({
			pattern: 'Solitary',
			peduncle_length: 9.5,
			flower_size_top: 1,
			axis_bend: 0.34,
			stem_width: 0.24,
			leaves: leaves({
				petiole: 1.25,
				count: 3,
				start: 0,
				end: 0.05,
				angle: 24,
				top_scale: 0.85,
				shape: {
					length: 4.6,
					width: 2.9,
					heart: 0.3,
					base_width: 0.5,
					widest: 0.3,
					tip_sharpness: 0.8,
					ruffle_freq: 1.5,
					ruffle_amp: 0.12,
					color: hex('#3f7a3a')
				}
			})
		})
	},

	orchid: {
		name: 'Moth orchid',
		species: 'Phalaenopsis amabilis',
		group: 'Bilateral flowers',
		flower: build({
			sepals: [single(90, 0.6, 86), pair(-52, 0.6, 88)],
			petals: [
				pair(14, 0.5, 84),
				// Labellum: two raised side lobes and a middle lobe.
				single(270, 0.3, 62, {
					shape: {
						length: 1.5,
						width: 1,
						base_width: 0.35,
						widest: 0.45,
						tip_sharpness: 0.85,
						curl: 0.14,
						tip_curl: -0.5,
						cup: 0.2,
						color: hex('#fbf3ee'),
						color_base: hex('#f0b92a')
					}
				}),
				pair(-28, 0.28, 34, {
					shape: {
						length: 0.95,
						width: 0.8,
						base_width: 0.3,
						widest: 0.6,
						tip_sharpness: 0.1,
						curl: 0.35,
						cup: 0.3,
						color: hex('#fdf3d8'),
						color_base: hex('#b8332f')
					}
				})
			],
			pistils: center,
			petal: {
				length: 2.7,
				width: 3,
				base_width: 0.35,
				widest: 0.56,
				tip_sharpness: 0.1,
				cup: -0.05,
				curl: 0.05,
				color: hex('#fdfbfd'),
				color_base: hex('#f3e6ee'),
				color_vein: hex('#faf1f6'),
				resolution: 20
			},
			sepal: {
				length: 2.6,
				width: 1.45,
				base_width: 0.4,
				widest: 0.5,
				tip_sharpness: 0.35,
				cup: 0.06,
				resolution: 16,
				color: hex('#fcf9fb'),
				color_base: hex('#e9e6cf')
			},
			receptacle: { height: 0.4, bulge_radius: 0.2, top_radius: 0.18, color: hex('#e9c7da') },
			pistil: {
				length: 0.55,
				base_radius: 0.17,
				tip_radius: 0.13,
				stigma_radius: 0.17,
				color: hex('#f7e3ee'),
				stigma_color: hex('#fdf5f9')
			}
		}),
		// Flowers in two rows on an arched stem.
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 7,
			rotation_angle: 180,
			peduncle_length: 9,
			internode_bottom: 1.9,
			internode_top: 1.2,
			angle_bottom: 68,
			angle_top: 40,
			branch_length_bottom: 1.3,
			branch_length_top: 0.6,
			flower_size_bottom: 0.66,
			flower_size_top: 0.5,
			age_distribution: 0.78,
			axis_bend: 0.5,
			stem_width: 0.1,
			stem_color: hex('#6d7a45'),
			leaves: leaves({
				petiole: 0,
				count: 4,
				start: 0,
				end: 0.01,
				angle: 62,
				rotation_angle: 180,
				top_scale: 0.8,
				shape: {
					length: 5,
					width: 2,
					base_width: 0.8,
					widest: 0.6,
					tip_sharpness: 0.2,
					curl: -0.25,
					crease: 0.3,
					color: hex('#4a7a3c')
				}
			})
		})
	},
	iris: {
		name: 'Bearded iris',
		species: 'Iris germanica',
		group: 'Bilateral flowers',
		flower: build({
			petals: [
				// Standards go up and close, falls hang down.
				ring(3, 0.35, 24, {
					offset: 30,
					shape: {
						length: 3.2,
						width: 2.4,
						base_width: 0.3,
						widest: 0.62,
						tip_sharpness: 0.25,
						curl: 0.16,
						cup: 0.3,
						ruffle_freq: 2,
						ruffle_amp: 0.04,
						color: hex('#8a62d6'),
						color_base: hex('#e9ddb0'),
						resolution: 22
					}
				}),
				ring(3, 0.6, 66, { offset: 90 }),
				// Beards.
				ring(3, 0.5, 58, {
					offset: 90,
					shape: {
						length: 1.6,
						width: 0.26,
						base_width: 0.2,
						widest: 0.5,
						curl: -0.12,
						tip_sharpness: 0.2,
						cup: -0.5,
						color: hex('#f3b71f'),
						resolution: 8
					}
				}),
				// Style arms, which are petal-like in this genus.
				ring(3, 0.2, 40, {
					offset: 90,
					shape: {
						length: 1.6,
						width: 0.7,
						base_width: 0.3,
						widest: 0.7,
						tip_sharpness: 0.2,
						curl: 0.12,
						cup: -0.3,
						color: hex('#cdbdf0'),
						resolution: 10
					}
				})
			],
			petal: {
				length: 3.9,
				width: 2.5,
				base_width: 0.35,
				widest: 0.6,
				tip_sharpness: 0.2,
				curl: -0.5,
				tip_curl: -0.08,
				cup: -0.08,
				ruffle_freq: 2.5,
				ruffle_amp: 0.16,
				color: hex('#4d2aa6'),
				color_base: hex('#efe6c4'),
				base_extent: 0.4,
				color_edge: hex('#6e4fc4'),
				resolution: 24
			},
			receptacle: { height: 0.9, bulge_radius: 0.26 }
		}),
		inflorescence: nodding(
			0.05,
			'#6a8f55',
			9,
			{
				petiole: 0,
				count: 5,
				start: 0,
				end: 0.04,
				angle: 12,
				rotation_angle: 180,
				top_scale: 0.8,
				shape: {
					length: 8.5,
					width: 0.95,
					base_width: 0.7,
					widest: 0.35,
					curl: -0.06,
					color: hex('#6f9a6a')
				}
			},
			0.16
		)
	},
	pansy: {
		name: 'Pansy',
		species: 'Viola × wittrockiana',
		group: 'Bilateral flowers',
		flower: build({
			petals: [
				pair(64, 0.6, 84, {
					shape: {
						length: 2.3,
						width: 2.7,
						base_width: 0.35,
						widest: 0.56,
						tip_sharpness: 0,
						ruffle_freq: 2,
						ruffle_amp: 0.05,
						color: hex('#5a2a9c'),
						resolution: 18
					}
				}),
				pair(4, 0.5, 80),
				single(270, 0.45, 78, {
					shape: {
						length: 2.3,
						width: 2.75,
						base_width: 0.4,
						widest: 0.56,
						tip_sharpness: 0,
						tip_width: 0.2,
						notch: 0.08,
						ruffle_freq: 2,
						ruffle_amp: 0.08,
						color: hex('#f6c62c'),
						color_base: hex('#2a1038'),
						base_extent: 0.58,
						resolution: 20
					}
				})
			],
			sepals: [ring(5, 0.8, 80, { offset: 18 })],
			pistils: center,
			petal: {
				length: 2.15,
				width: 2.3,
				base_width: 0.35,
				widest: 0.54,
				tip_sharpness: 0,
				ruffle_freq: 2,
				ruffle_amp: 0.06,
				color: hex('#f8d048'),
				color_base: hex('#2a1038'),
				base_extent: 0.55,
				resolution: 18
			},
			receptacle: { height: 0.4, top_radius: 0.16, bulge_radius: 0.2 },
			pistil: { length: 0.22, stigma_radius: 0.17, stigma_color: hex('#e8c21e') }
		}),
		inflorescence: nodding(
			0.42,
			'#5a8a45',
			6,
			{
				petiole: 0.6,
				count: 5,
				start: 0.02,
				end: 0.45,
				angle: 58,
				shape: {
					length: 1.9,
					heart: 0.12,
					width: 1,
					base_width: 0.2,
					widest: 0.45,
					tip_sharpness: 0.4,
					ruffle_freq: 3,
					ruffle_amp: 0.05
				}
			},
			0.09
		)
	},
	saxifrage: {
		name: 'Strawberry saxifrage',
		species: 'Saxifraga stolonifera',
		group: 'Bilateral flowers',
		flower: build({
			// Paper figure 14e: two long petals below three short ones.
			petals: [
				pair(-70, 0.55, 78, {
					shape: {
						length: 3.3,
						width: 1.15,
						base_width: 0.2,
						widest: 0.55,
						tip_sharpness: 0.6,
						curl: 0.05,
						color: hex('#fbfbf7')
					}
				}),
				single(90, 0.5, 66),
				pair(35, 0.5, 66)
			],
			stamens: [ring(10, 0.35, 48)],
			pistils: [ring(2, 0.03, 14)],
			petal: {
				length: 1.15,
				width: 0.75,
				base_width: 0.2,
				widest: 0.45,
				tip_sharpness: 0.8,
				color: hex('#f3b9d2'),
				color_base: hex('#f4d530'),
				color_spots: hex('#c21f5c'),
				resolution: 18
			},
			stamen: {
				filament_length: 0.95,
				filament_radius: 0.022,
				anther_length: 0.14,
				anther_width: 0.12,
				color: hex('#fdf3f7'),
				anther_color: hex('#d9609a')
			},
			pistil: { length: 0.7, base_radius: 0.14, tip_radius: 0.03, stigma_radius: 0.05 },
			receptacle: { height: 0.4, top_radius: 0.24 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 9,
			peduncle_length: 6.5,
			internode_bottom: 1.3,
			internode_top: 0.55,
			angle_bottom: 58,
			angle_top: 25,
			branch_length_bottom: 2.6,
			branch_length_top: 0.8,
			flower_size_bottom: 0.52,
			flower_size_top: 0.42,
			tropism: 0.1,
			age_distribution: 0.8,
			stem_width: 0.07,
			stem_color: hex('#a8705a'),
			leaves: leaves({
				petiole: 0.8,
				count: 6,
				start: 0,
				end: 0.02,
				angle: 66,
				shape: {
					length: 2.4,
					width: 3,
					base_width: 0.5,
					heart: 0.26,
					widest: 0.45,
					tip_sharpness: 0,
					ruffle_freq: 5,
					ruffle_amp: 0.05,
					color: hex('#4f7f48'),
					color_vein: hex('#b9cfae')
				}
			})
		})
	}
} satisfies Record<string, Preset>;
