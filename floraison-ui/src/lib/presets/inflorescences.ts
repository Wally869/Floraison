/** Inflorescence presets. Seven of them are the examples of paper figure 14. */

import { flowerRing, inflorescence, leaves, petal } from '../params';
import { build, hex, pair, ring, single, spiral, type Preset } from './build';

const center = [ring(1, 0, 0)];

/** Small open flower, used for clusters where one flower is not prominent. */
const floret = (petals: number, color: string, eye: string, width = 0.9, stamens = petals) =>
	build({
		petals: [ring(petals, 0.55, 80)],
		stamens: stamens ? [ring(stamens, 0.25, 25)] : [],
		petal: {
			length: 1.5,
			width,
			base_width: 0.35,
			widest: 0.6,
			tip_sharpness: 0.1,
			color: hex(color),
			color_base: hex(eye),
			base_extent: 0.3,
			resolution: 8
		},
		stamen: { filament_length: 0.5, anther_length: 0.16, anther_width: 0.12, segments: 4 },
		receptacle: { height: 0.5, top_radius: 0.18, bulge_radius: 0.2, segments: 8 }
	});

export const inflorescences = {
	lycoris: {
		name: 'Red spider lily',
		species: 'Lycoris radiata',
		group: 'Inflorescences',
		flower: build({
			// Narrow tepals that roll back, and stamens much longer than them.
			petals: [ring(6, 0.55, 48)],
			stamens: [ring(6, 0.25, 32)],
			pistils: center,
			petal: {
				length: 3.2,
				width: 0.5,
				base_width: 0.25,
				widest: 0.5,
				tip_sharpness: 0.6,
				curl: -0.45,
				tip_curl: -0.5,
				ruffle_freq: 7,
				ruffle_amp: 0.1,
				color: hex('#ee3626'),
				resolution: 16
			},
			stamen: {
				filament_length: 5,
				filament_radius: 0.028,
				curl: 0.24,
				anther_length: 0.32,
				anther_width: 0.1,
				anther_angle: 80,
				color: hex('#f2553f'),
				anther_color: hex('#8c1822')
			},
			pistil: {
				length: 5,
				curl: 0.1,
				base_radius: 0.03,
				tip_radius: 0.025,
				stigma_radius: 0.05,
				color: hex('#f2553f')
			},
			receptacle: { height: 0.8, bulge_radius: 0.24, top_radius: 0.18 }
		}),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 7,
			peduncle_length: 13,
			angle_bottom: 84,
			angle_top: 60,
			branch_length_bottom: 0.9,
			branch_length_top: 0.9,
			flower_size_bottom: 1,
			flower_size_top: 1,
			age_distribution: 1,
			stem_width: 0.16
		})
	},
	allium: {
		name: 'Rosy garlic',
		species: 'Allium roseum',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#e79cc4'),
			petals: [ring(6, 0.55, 48)],
			stamens: [ring(6, 0.3, 20)],
			pistils: center,
			petal: {
				length: 2.4,
				width: 1.25,
				base_width: 0.45,
				widest: 0.5,
				tip_sharpness: 0.4,
				curl: 0.08,
				cup: 0.25,
				color: hex('#f6d3e4'),
				color_vein: hex('#dd9cc3'),
				resolution: 10
			},
			stamen: { filament_length: 1.1, anther_length: 0.3 },
			pistil: { length: 1, ovary_radius: 0.22, ovary_length: 0.5, stigma_radius: 0.06 }
		}),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 30,
			peduncle_length: 11,
			angle_bottom: 100,
			angle_top: 0,
			branch_length_bottom: 2.6,
			branch_length_top: 2.8,
			flower_size_bottom: 0.62,
			flower_size_top: 0.58,
			age_distribution: 0.85,
			stem_width: 0.12
		})
	},
	alliumGiant: {
		name: 'Giant allium',
		species: 'Allium giganteum',
		group: 'Inflorescences',
		flower: floret(6, '#a45cc8', '#6d3a94', 0.5),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 250,
			peduncle_length: 16,
			angle_bottom: 160,
			angle_top: 0,
			branch_length_bottom: 3,
			branch_length_top: 3,
			flower_size_bottom: 0.44,
			flower_size_top: 0.44,
			age_distribution: 0.95,
			stem_width: 0.13,
			stem_color: hex('#6f9350'),
			leaves: leaves({
				petiole: 0,
				count: 6,
				start: 0,
				end: 0.01,
				angle: 48,
				top_scale: 0.8,
				shape: { length: 7, width: 1.7, base_width: 0.8, curl: -0.45, color: hex('#7f9f76') }
			})
		})
	},
	cimicifuga: {
		name: 'Bugbane',
		species: 'Cimicifuga simplex',
		group: 'Inflorescences',
		flower: build({
			// The sepals fall early. The many white stamens make the flower.
			stamens: [spiral(26, [0.1, 0.8], [10, 85])],
			pistils: center,
			stamen: {
				filament_length: 1.6,
				filament_radius: 0.06,
				anther_length: 0.3,
				anther_width: 0.28,
				segments: 4,
				color: hex('#ffffff'),
				anther_color: hex('#fffdf0')
			},
			pistil: { length: 0.6, ovary_radius: 0.14 },
			receptacle: { height: 0.4, top_radius: 0.26, bulge_radius: 0.28, dome: 0.2, segments: 8 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 150,
			peduncle_length: 6,
			internode_bottom: 0.15,
			internode_top: 0.06,
			angle_bottom: 86,
			angle_top: 50,
			branch_length_bottom: 0.35,
			branch_length_top: 0.08,
			flower_size_bottom: 0.4,
			flower_size_top: 0.2,
			age_distribution: 0.62,
			axis_bend: 0.24,
			stem_width: 0.09,
			stem_color: hex('#6d6a42'),
			leaves: leaves({
				petiole: 0.9,
				leaflets: 7,
				leaflet_fan: 0.35,
				count: 4,
				start: 0.05,
				end: 0.35,
				angle: 62,
				shape: {
					length: 1.5,
					width: 0.75,
					base_width: 0.1,
					tip_width: 0.15,
					fringe: 0.08,
					color: hex('#46703a')
				}
			})
		})
	},
	brassica: {
		name: 'Field mustard',
		species: 'Brassica rapa',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#c9cc4a'),
			petals: [ring(4, 0.55, 76, { offset: 45 })],
			sepals: [ring(4, 0.75, 45)],
			stamens: [ring(6, 0.28, 14)],
			pistils: center,
			petal: {
				length: 2,
				width: 1.5,
				base_width: 0.2,
				widest: 0.68,
				tip_sharpness: 0,
				tip_width: 0.35,
				color: hex('#fbdd2a'),
				color_vein: hex('#eec31a'),
				resolution: 10
			},
			sepal: { color: hex('#b9c24a') },
			stamen: { filament_length: 1.1 },
			pistil: { length: 1.3, base_radius: 0.09, tip_radius: 0.07, stigma_radius: 0.1 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 34,
			peduncle_length: 6,
			internode_bottom: 0.3,
			internode_top: 0.02,
			angle_bottom: 72,
			angle_top: 12,
			branch_length_bottom: 2.6,
			branch_length_top: 0.7,
			flower_size_bottom: 0.62,
			flower_size_top: 0.24,
			age_distribution: 0.55,
			tropism: 0.18,
			stem_width: 0.11,
			leaves: leaves({
				petiole: 0.18,
				count: 3,
				start: 0.04,
				end: 0.36,
				angle: 50,
				shape: { length: 4, width: 1.7, base_width: 0.9, ruffle_freq: 3, ruffle_amp: 0.12 }
			})
		})
	},
	clematis: {
		name: 'Sweet autumn clematis',
		species: 'Clematis terniflora',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#e9ecc4'),
			petals: [ring(4, 0.55, 84)],
			stamens: [spiral(24, [0.15, 0.45], [12, 55])],
			pistils: [ring(5, 0.06, 6)],
			petal: {
				length: 2.7,
				width: 0.85,
				base_width: 0.35,
				widest: 0.6,
				tip_sharpness: 0.3,
				tip_curl: -0.12,
				color: hex('#fdfbee'),
				resolution: 10
			},
			stamen: {
				filament_length: 1.1,
				filament_radius: 0.03,
				anther_length: 0.26,
				segments: 4,
				color: hex('#fbfbf0'),
				anther_color: hex('#e8dba0')
			},
			pistil: { length: 0.9, base_radius: 0.04, stigma_radius: 0.04 }
		}),
		inflorescence: inflorescence({
			pattern: 'Dichasium',
			recursion_depth: 5,
			peduncle_length: 3.5,
			head_length: 1.4,
			head_ratio: 0.72,
			branch_length_bottom: 2.2,
			length_ratio: 0.66,
			angle_bottom: 46,
			angle_ratio: 0.92,
			rotation_angle: 90,
			flower_size_bottom: 0.62,
			size_ratio: 0.93,
			age_distribution: 0.72,
			tropism: 0.16,
			stem_width: 0.09,
			leaves: leaves({
				petiole: 0.7,
				leaflets: 5,
				count: 4,
				per_node: 2,
				start: 0.15,
				end: 0.85,
				angle: 72,
				rotation_angle: 90,
				shape: {
					length: 1.7,
					width: 1.25,
					heart: 0.12,
					base_width: 0.2,
					widest: 0.3,
					color: hex('#4d7d3a')
				}
			}),
			bract: petal({
				length: 1.9,
				width: 1.1,
				base_width: 0.35,
				widest: 0.3,
				tip_sharpness: 0.9,
				curl: -0.15,
				crease: 0.25,
				resolution: 8,
				color: hex('#4d7d3a')
			})
		})
	},
	hydrangeaLacecap: {
		name: 'Lacecap hydrangea',
		species: 'Hydrangea macrophylla f. normalis',
		group: 'Inflorescences',
		// The small fertile flowers of the disk.
		flower: build({
			petals: [ring(5, 0.55, 80)],
			stamens: [ring(9, 0.3, 26)],
			petal: {
				length: 0.95,
				width: 0.72,
				base_width: 0.35,
				widest: 0.45,
				tip_sharpness: 0.5,
				cup: 0.2,
				color: hex('#7d97e4'),
				resolution: 5
			},
			stamen: {
				filament_length: 1.3,
				filament_radius: 0.035,
				anther_length: 0.26,
				anther_width: 0.2,
				segments: 4,
				color: hex('#eef0fb'),
				anther_color: hex('#f3ecc9')
			},
			receptacle: { segments: 8, height: 0.5, color: hex('#6f86d6') }
		}),
		inflorescence: inflorescence({
			// A flat head of small clusters, and a ring of large sterile flowers.
			pattern: 'Corymb',
			branch_count: 19,
			peduncle_length: 6,
			internode_bottom: 0.07,
			internode_top: 0.02,
			angle_bottom: 62,
			angle_top: 8,
			branch_length_bottom: 1.65,
			branch_length_top: 1.25,
			dome: 0.22,
			age_distribution: 0.42,
			irregularity: 0.35,
			flower_size_bottom: 1,
			flower_size_top: 1,
			stem_width: 0.17,
			stem_color: hex('#7f9a5e'),
			sub: inflorescence({
				pattern: 'Corymb',
				branch_count: 16,
				peduncle_length: 0.1,
				internode_bottom: 0.03,
				internode_top: 0.01,
				angle_bottom: 60,
				angle_top: 5,
				branch_length_bottom: 0.56,
				branch_length_top: 0.4,
				dome: 0.3,
				flower_size_bottom: 0.235,
				flower_size_top: 0.22,
				stem_width: 0.045,
				stem_color: hex('#8a9ac8')
			}),
			rings: [
				flowerRing({
					count: 9,
					radius: 3.0,
					height: 0.62,
					start: 0.2,
					facing: 32,
					flower_size: 0.4,
					flower: build({
						petals: [ring(2, 0.35, 82), ring(2, 0.45, 86, { offset: 90 })],
						pistils: center,
						petal: {
							length: 3.3,
							width: 3.7,
							base_width: 0.8,
							widest: 0.55,
							tip_sharpness: 0.35,
							cup: 0.05,
							tip_curl: -0.06,
							ruffle_freq: 1.5,
							ruffle_amp: 0.08,
							color: hex('#8288ea'),
							color_base: hex('#b9b6f2'),
							color_edge: hex('#9a86e4'),
							color_vein: hex('#6a66d0'),
							resolution: 14
						},
						pistil: { length: 0.3, stigma_radius: 0.24, stigma_color: hex('#8fa6ee') },
						receptacle: { segments: 8, height: 0.4 }
					})
				})
			],
			leaves: leaves({
				count: 4,
				per_node: 2,
				start: 0.4,
				end: 0.78,
				angle: 72,
				rotation_angle: 90,
				top_scale: 0.85,
				shape: {
					length: 5,
					width: 3.7,
					base_width: 0.5,
					widest: 0.42,
					curl: -0.2,
					fringe: 0.03,
					color: hex('#4f7f38')
				}
			})
		})
	},
	hydrangeaMophead: {
		name: 'Mophead hydrangea',
		species: 'Hydrangea macrophylla',
		group: 'Inflorescences',
		flower: build({
			petals: [ring(2, 0.4, 80), ring(2, 0.5, 84, { offset: 90 })],
			pistils: center,
			petal: {
				length: 1.9,
				width: 2.15,
				base_width: 0.35,
				widest: 0.56,
				tip_sharpness: 0.2,
				cup: 0.08,
				color: hex('#ec7fb8'),
				color_base: hex('#f8e6c8'),
				color_edge: hex('#d765b4'),
				resolution: 7
			},
			pistil: { length: 0.18, stigma_radius: 0.14, stigma_color: hex('#d5cc74') },
			receptacle: { segments: 8, height: 0.35 }
		}),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 135,
			peduncle_length: 7,
			angle_bottom: 122,
			angle_top: 0,
			branch_length_bottom: 2.7,
			branch_length_top: 2.7,
			flower_size_bottom: 0.56,
			flower_size_top: 0.52,
			age_distribution: 1,
			stem_width: 0.16,
			leaves: leaves({
				count: 4,
				per_node: 2,
				start: 0.3,
				end: 0.6,
				angle: 70,
				rotation_angle: 90,
				shape: { length: 5, width: 3, base_width: 0.4, widest: 0.42, curl: -0.25 }
			})
		})
	},

	martagon: {
		name: 'Turk’s cap lily',
		species: 'Lilium martagon',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#c98aa6'),
			// The tepals roll back until they touch the pedicel.
			petals: [ring(6, 0.6, 78)],
			stamens: [ring(6, 0.25, 30)],
			pistils: center,
			petal: {
				length: 2.6,
				width: 0.85,
				base_width: 0.5,
				widest: 0.4,
				tip_sharpness: 0.5,
				curl: -1.15,
				tip_curl: -0.4,
				color: hex('#e391b5'),
				color_base: hex('#b04a7c'),
				color_spots: hex('#7a1f4c'),
				resolution: 20
			},
			stamen: {
				filament_length: 2,
				curl: -0.12,
				anther_length: 0.45,
				anther_width: 0.13,
				anther_angle: 85,
				color: hex('#f2d3bd'),
				anther_color: hex('#c0501c')
			},
			pistil: { length: 2.2, curl: 0.15 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 13,
			peduncle_length: 7,
			internode_bottom: 0.95,
			internode_top: 0.45,
			angle_bottom: 62,
			angle_top: 25,
			branch_length_bottom: 2.6,
			branch_length_top: 0.8,
			flower_size_bottom: 0.82,
			flower_size_top: 0.5,
			tropism: -0.88,
			age_distribution: 0.62,
			stem_width: 0.13,
			leaves: leaves({
				petiole: 0,
				count: 12,
				per_node: 6,
				start: 0.14,
				end: 0.3,
				angle: 74,
				rotation_angle: 30,
				shape: { length: 3.6, width: 1 }
			})
		})
	},
	lavender: {
		name: 'Lavender',
		species: 'Lavandula angustifolia',
		group: 'Inflorescences',
		flower: build({
			tube: {
				radius: 0.4,
				length: 2.3,
				base_radius: 0.3,
				throat_radius: 0.34,
				mouth_radius: 0.7,
				lobes: 5,
				lobe_depth: 0.3,
				lobe_sharpness: 0.2,
				color: hex('#8f78dd'),
				color_throat: hex('#5b3fa8'),
				resolution: 8
			},
			// The dark calyx covers most of the corolla.
			sepals: [ring(5, 1.25, 4)],
			sepal: {
				length: 1.7,
				width: 0.78,
				base_width: 0.6,
				tip_sharpness: 0.4,
				cup: 0.2,
				resolution: 5,
				color: hex('#65518f')
			},
			receptacle: { segments: 8, height: 0.3, bulge_radius: 0.4, top_radius: 0.35 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 72,
			branches_per_node: 8,
			rotation_angle: 22.5,
			peduncle_length: 10,
			internode_bottom: 0.78,
			internode_top: 0.4,
			angle_bottom: 58,
			angle_top: 24,
			branch_length_bottom: 0.12,
			branch_length_top: 0.05,
			flower_size_bottom: 0.37,
			flower_size_top: 0.3,
			age_distribution: 0.5,
			axis_bend: 0.1,
			stem_width: 0.09,
			stem_color: hex('#7f9a72'),
			leaves: leaves({
				petiole: 0,
				count: 8,
				per_node: 2,
				start: 0.02,
				end: 0.3,
				angle: 28,
				rotation_angle: 90,
				shape: { length: 3, width: 0.32, base_width: 0.16, color: hex('#8aa488') }
			})
		})
	},
	foxglove: {
		name: 'Foxglove',
		species: 'Digitalis purpurea',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#d3d8a0'),
			sepals: [ring(5, 0.75, 40)],
			stamens: [ring(4, 0.2, 5)],
			tube: {
				length: 3.4,
				base_radius: 0.32,
				throat_radius: 0.72,
				mouth_radius: 1,
				rim_curl: 0.3,
				lobes: 4,
				lobe_depth: 0.12,
				lobe_sharpness: 0.1,
				color: hex('#c455a8'),
				color_throat: hex('#dfa0d0'),
				throat_extent: 0.3,
				color_inside: hex('#fbeef7'),
				color_spots: hex('#6a1440'),
				resolution: 16
			},
			sepal: { length: 1.1, width: 0.7 },
			stamen: { filament_length: 1.8 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 38,
			one_sided: 0.5,
			peduncle_length: 6,
			internode_bottom: 0.44,
			internode_top: 0.12,
			angle_bottom: 112,
			angle_top: 45,
			branch_length_bottom: 0.3,
			branch_length_top: 0.08,
			flower_size_bottom: 0.86,
			flower_size_top: 0.24,
			tropism: -0.42,
			age_distribution: 0.62,
			stem_width: 0.17,
			leaves: leaves({
				count: 9,
				start: 0,
				end: 0.27,
				angle: 62,
				top_scale: 0.45,
				shape: { length: 5, width: 2, base_width: 0.35, widest: 0.42 }
			})
		})
	},
	lilyOfTheValley: {
		name: 'Lily of the valley',
		species: 'Convallaria majalis',
		group: 'Inflorescences',
		flower: build({
			tube: {
				length: 1.75,
				base_radius: 0.5,
				throat_radius: 1.15,
				mouth_radius: 0.78,
				rim_curl: 0.95,
				lobes: 6,
				lobe_depth: 0.2,
				lobe_sharpness: 0.5,
				color: hex('#fdfef9'),
				color_throat: hex('#eef5dc')
			},
			stamens: [ring(6, 0.2, 10)],
			stamen: { filament_length: 0.4 },
			receptacle: { height: 0.25 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 11,
			rotation_angle: 137.5,
			one_sided: 0.6,
			peduncle_length: 5,
			internode_bottom: 0.75,
			internode_top: 0.4,
			angle_bottom: 62,
			angle_top: 45,
			branch_length_bottom: 1.15,
			branch_length_top: 0.6,
			flower_size_bottom: 0.5,
			flower_size_top: 0.3,
			tropism: -0.92,
			age_distribution: 0.75,
			axis_bend: 0.22,
			stem_width: 0.07,
			leaves: leaves({
				petiole: 0.12,
				count: 2,
				start: 0,
				end: 0.02,
				angle: 13,
				rotation_angle: 180,
				top_scale: 0.9,
				shape: { length: 8, width: 3.3, base_width: 0.6, widest: 0.45, cup: 0.16, curl: -0.1 }
			})
		})
	},
	astilbe: {
		name: 'Astilbe',
		species: 'Astilbe × arendsii',
		group: 'Inflorescences',
		flower: build({
			petals: [ring(5, 0.5, 58)],
			stamens: [ring(3, 0.25, 32)],
			petal: {
				length: 2.1,
				width: 0.6,
				base_width: 0.25,
				widest: 0.65,
				tip_sharpness: 0.2,
				color: hex('#e8588e'),
				color_base: hex('#c22f6c'),
				resolution: 4
			},
			stamen: {
				filament_length: 1.8,
				filament_radius: 0.04,
				anther_length: 0.25,
				anther_width: 0.2,
				segments: 3,
				color: hex('#f3a3c2'),
				anther_color: hex('#b0386e')
			},
			receptacle: { height: 0.3, segments: 6, color: hex('#c05a80') }
		}),
		// A plume: branches that are shorter toward the top, each one a raceme.
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 50,
			peduncle_length: 7,
			internode_bottom: 0.3,
			internode_top: 0.12,
			angle_bottom: 62,
			angle_top: 18,
			branch_length_bottom: 0.1,
			branch_length_top: 0.05,
			flower_size_bottom: 1,
			flower_size_top: 0.75,
			sub_count_top: 0.25,
			age_distribution: 0.78,
			axis_bend: 0.12,
			stem_width: 0.12,
			stem_color: hex('#8a5a4a'),
			leaves: leaves({
				petiole: 0.9,
				leaflets: 9,
				count: 6,
				start: 0.02,
				end: 0.3,
				angle: 58,
				shape: {
					length: 1.3,
					width: 0.65,
					base_width: 0.1,
					tip_sharpness: 1,
					fringe: 0.06,
					ruffle_freq: 4,
					ruffle_amp: 0.03
				}
			}),
			sub: inflorescence({
				pattern: 'Raceme',
				branch_count: 34,
				peduncle_length: 0.45,
				internode_bottom: 0.13,
				internode_top: 0.08,
				angle_bottom: 72,
				angle_top: 25,
				branch_length_bottom: 0.16,
				branch_length_top: 0.05,
				flower_size_bottom: 0.19,
				flower_size_top: 0.13,
				axis_bend: -0.18,
				stem_width: 0.035,
				stem_color: hex('#a85a68')
			})
		})
	},
	queenAnnesLace: {
		name: 'Queen Anne’s lace',
		species: 'Daucus carota',
		group: 'Inflorescences',
		flower: floret(5, '#fdfdf9', '#eef2dc', 1, 0),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 36,
			peduncle_length: 11,
			angle_bottom: 62,
			angle_top: 0,
			branch_length_bottom: 4.3,
			branch_length_top: 3.1,
			flower_size_bottom: 1,
			flower_size_top: 0.85,
			age_distribution: 0.9,
			tropism: 0.35,
			stem_width: 0.11,
			leaves: leaves({
				petiole: 0.7,
				leaflets: 19,
				count: 5,
				start: 0.03,
				end: 0.6,
				angle: 48,
				top_scale: 0.55,
				shape: {
					length: 1.3,
					width: 0.22,
					base_width: 0.08,
					tip_width: 0.3,
					fringe: 0.2,
					resolution: 6,
					color: hex('#5f8f45')
				}
			}),
			// The pinnate bracts are the field mark of the species.
			bract: petal({
				length: 2.4,
				width: 0.16,
				base_width: 0.1,
				tip_sharpness: 0.9,
				curl: -0.3,
				resolution: 5,
				color: hex('#6d9350')
			}),
			sub: inflorescence({
				pattern: 'Umbel',
				branch_count: 26,
				peduncle_length: 0.01,
				angle_bottom: 66,
				angle_top: 0,
				branch_length_bottom: 0.98,
				branch_length_top: 0.6,
				flower_size_bottom: 0.2,
				flower_size_top: 0.16,
				tropism: 0.3,
				stem_width: 0.03,
				stem_color: hex('#86a864')
			})
		})
	},
	kanzan: {
		name: 'Kanzan cherry cluster',
		species: 'Prunus ‘Kanzan’',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#d9427c'),
			// A double form: stamens have become petals.
			petals: [spiral(26, [0.06, 0.55], [6, 86], { innerScale: 0.65 })],
			sepals: [ring(5, 0.75, 70)],
			stamens: [ring(10, 0.12, 10)],
			petal: {
				length: 1.9,
				width: 1.5,
				base_width: 0.3,
				widest: 0.6,
				tip_sharpness: 0,
				tip_width: 0.4,
				notch: 0.12,
				cup: 0.16,
				curl: 0.12,
				ruffle_freq: 1.5,
				ruffle_amp: 0.07,
				color: hex('#f29abb'),
				color_edge: hex('#fbd4e1'),
				resolution: 10
			},
			sepal: { length: 1.2, color: hex('#8a4038') },
			receptacle: { height: 1, color: hex('#8a4a3c') },
			stamen: { filament_length: 0.6, filament_radius: 0.015 },
			jitter: { angle: 7, size: 0.1 }
		}),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 7,
			peduncle_length: 1.2,
			angle_bottom: 78,
			angle_top: 25,
			branch_length_bottom: 2.7,
			branch_length_top: 2.2,
			flower_size_bottom: 1.08,
			flower_size_top: 0.98,
			tropism: -0.55,
			age_distribution: 0.8,
			stem_width: 0.13,
			stem_color: hex('#7a8a3e'),
			leaves: leaves({
				count: 3,
				start: 0.3,
				end: 0.9,
				angle: 55,
				rotation_angle: 120,
				top_scale: 0.8,
				shape: { length: 3, width: 1.4, color: hex('#8a5a3a'), color_base: hex('#6d7a34') }
			})
		})
	},
	delphinium: {
		name: 'Delphinium',
		species: 'Delphinium elatum',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#8f9ec0'),
			petals: [
				ring(5, 0.6, 76),
				// The "bee": small dark petals in the center.
				ring(4, 0.3, 40, {
					shape: {
						length: 0.9,
						width: 0.6,
						widest: 0.6,
						tip_sharpness: 0,
						notch: 0.2,
						curl: 0.2,
						color: hex('#f4f1fb'),
						color_base: hex('#2a1f4a'),
						resolution: 6
					}
				})
			],
			petal: {
				length: 2.1,
				width: 1.7,
				base_width: 0.35,
				widest: 0.58,
				tip_sharpness: 0.2,
				cup: 0.14,
				color: hex('#3350c8'),
				color_edge: hex('#6a56d6'),
				resolution: 9
			}
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 58,
			peduncle_length: 5,
			internode_bottom: 0.26,
			internode_top: 0.13,
			angle_bottom: 78,
			angle_top: 30,
			branch_length_bottom: 1.5,
			branch_length_top: 0.3,
			flower_size_bottom: 0.6,
			flower_size_top: 0.28,
			age_distribution: 0.68,
			stem_width: 0.14,
			leaves: leaves({
				petiole: 0.9,
				leaflets: 7,
				leaflet_fan: 1,
				count: 5,
				start: 0.02,
				end: 0.26,
				angle: 62,
				shape: {
					length: 2.3,
					width: 0.75,
					base_width: 0.12,
					widest: 0.6,
					tip_sharpness: 0.8,
					fringe: 0.1,
					tip_width: 0.12
				}
			})
		})
	},
	lupine: {
		name: 'Lupine',
		species: 'Lupinus polyphyllus',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#e3e2a6'),
			// Pea flower: banner on top, two wings that enclose the keel.
			petals: [
				single(90, 0.45, 12, {
					shape: {
						length: 1.8,
						width: 1.6,
						base_width: 0.4,
						widest: 0.5,
						tip_sharpness: 0.1,
						curl: -0.32,
						crease: 0.3,
						color: hex('#f3b3d8'),
						color_base: hex('#fbf3e0'),
						resolution: 7
					}
				}),
				pair(-20, 0.45, 26)
			],
			petal: {
				length: 1.8,
				width: 1.2,
				base_width: 0.35,
				widest: 0.6,
				tip_sharpness: 0.1,
				curl: 0.3,
				cup: 0.5,
				color: hex('#6a48b8'),
				resolution: 7
			},
			receptacle: { segments: 8, height: 0.3, color: hex('#7a5a9a') }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 102,
			branches_per_node: 6,
			rotation_angle: 30,
			peduncle_length: 5,
			internode_bottom: 0.72,
			internode_top: 0.26,
			angle_bottom: 80,
			angle_top: 30,
			branch_length_bottom: 0.4,
			branch_length_top: 0.12,
			flower_size_bottom: 0.52,
			flower_size_top: 0.3,
			age_distribution: 0.6,
			stem_width: 0.14,
			leaves: leaves({
				petiole: 1.2,
				leaflets: 11,
				leaflet_fan: 1,
				count: 7,
				start: 0.05,
				end: 0.27,
				angle: 55,
				top_scale: 0.7,
				shape: { length: 2.5, width: 0.5, base_width: 0.12, widest: 0.65 }
			})
		})
	},
	grapeHyacinth: {
		name: 'Grape hyacinth',
		species: 'Muscari armeniacum',
		group: 'Inflorescences',
		flower: build({
			tube: {
				length: 2,
				base_radius: 0.45,
				throat_radius: 0.95,
				mouth_radius: 0.42,
				rim_curl: 0.22,
				lobes: 6,
				lobe_depth: 0.12,
				color: hex('#4654c4'),
				color_throat: hex('#3a46ae'),
				color_rim: hex('#f4f6ff'),
				resolution: 9
			},
			receptacle: { segments: 8, height: 0.2, color: hex('#5a6ab8') }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 72,
			peduncle_length: 7,
			internode_bottom: 0.1,
			internode_top: 0.05,
			angle_bottom: 112,
			angle_top: 15,
			branch_length_bottom: 0.4,
			branch_length_top: 0.1,
			flower_size_bottom: 0.38,
			flower_size_top: 0.2,
			tropism: -0.55,
			age_distribution: 0.85,
			stem_width: 0.11,
			leaves: leaves({
				petiole: 0,
				count: 5,
				start: 0,
				end: 0.02,
				angle: 24,
				top_scale: 0.8,
				shape: { length: 8, width: 0.4, base_width: 0.35, curl: -0.55, crease: 0.6 }
			})
		})
	},
	forgetMeNot: {
		name: 'Forget-me-not',
		species: 'Myosotis scorpioides',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#d59ac8'),
			petals: [ring(5, 0.5, 84)],
			sepals: [ring(5, 0.75, 45, { offset: 36 })],
			// The yellow eye.
			tube: {
				radius: 0.3,
				length: 0.35,
				base_radius: 0.2,
				throat_radius: 0.3,
				mouth_radius: 0.42,
				lobe_depth: 0.1,
				resolution: 5,
				color: hex('#f6d23a'),
				color_throat: hex('#c98a1a')
			},
			petal: {
				length: 1.7,
				width: 1.75,
				base_width: 0.4,
				widest: 0.6,
				tip_sharpness: 0,
				color: hex('#4f93ea'),
				color_base: hex('#f4f7ff'),
				base_extent: 0.25,
				resolution: 9
			}
		}),
		// The coiled "scorpion tail" is the drepanium of paper figure 13g.
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 5,
			peduncle_length: 4.5,
			angle_bottom: 42,
			angle_top: 34,
			rotation_angle: 100,
			branch_length_bottom: 1.6,
			branch_length_top: 1.2,
			flower_size_bottom: 1,
			flower_size_top: 0.9,
			age_distribution: 0.62,
			stem_width: 0.075,
			sub: inflorescence({
				pattern: 'Drepanium',
				recursion_depth: 7,
				rotation_angle: 0,
				peduncle_length: 1.2,
				angle_bottom: 34,
				angle_ratio: 1.08,
				branch_length_bottom: 0.6,
				length_ratio: 0.74,
				head_length: 0.4,
				head_ratio: 0.72,
				flower_size_bottom: 0.3,
				size_ratio: 0.78,
				stem_width: 0.05
			}),
			leaves: leaves({
				petiole: 0,
				count: 7,
				start: 0.05,
				end: 0.85,
				angle: 48,
				shape: { length: 2.8, width: 0.8, base_width: 0.4 }
			})
		})
	},
	bleedingHeart: {
		name: 'Bleeding heart',
		species: 'Lamprocapnos spectabilis',
		group: 'Inflorescences',
		flower: build({
			// Two outer petals make a flat heart, two inner ones hang out of it.
			petals: [
				ring(2, 0.3, -8, {
					offset: 125,
					shape: {
						length: 3.5,
						width: 4.1,
						base_width: 0.5,
						heart: 0.17,
						widest: 0.24,
						tip_sharpness: 0.9,
						curl: 0.1,
						tip_curl: -0.75,
						cup: 0.36,
						color: hex('#ea4a80'),
						color_edge: hex('#f27aa2'),
						resolution: 20
					}
				}),
				ring(2, 0.2, 2, {
					offset: 215,
					shape: {
						length: 4.3,
						width: 0.95,
						base_width: 0.15,
						widest: 0.84,
						tip_sharpness: 0.3,
						cup: 0.45,
						color: hex('#fdf5f4'),
						resolution: 10
					}
				})
			],
			bud: hex('#e0708f'),
			jitter: { angle: 1.5, shape: 0.1 },
			receptacle: { height: 0.3, bulge_radius: 0.25, color: hex('#c96a84') }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 11,
			// All flowers hang in one row below the arched axis.
			rotation_angle: 137.5,
			one_sided: 0.93,
			peduncle_length: 6.5,
			internode_bottom: 1.3,
			internode_top: 0.6,
			angle_bottom: 80,
			angle_top: 70,
			branch_length_bottom: 1.25,
			branch_length_top: 0.4,
			flower_size_bottom: 0.52,
			flower_size_top: 0.2,
			tropism: -1,
			age_distribution: 0.68,
			axis_bend: 0.6,
			stem_width: 0.09,
			stem_color: hex('#a0604e'),
			leaves: leaves({
				petiole: 0.8,
				leaflets: 5,
				leaflet_fan: 0.5,
				count: 5,
				start: 0.08,
				end: 0.32,
				angle: 55,
				shape: { length: 2, width: 1.2, fringe: 0.16, tip_width: 0.35, base_width: 0.15 }
			})
		})
	},
	lilac: {
		name: 'Lilac',
		species: 'Syringa vulgaris',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#9c4f9e'),
			tube: {
				length: 2.1,
				base_radius: 0.2,
				throat_radius: 0.24,
				mouth_radius: 1.5,
				lobes: 4,
				lobe_depth: 0.46,
				lobe_sharpness: 0.25,
				color: hex('#c39adf'),
				color_throat: hex('#8c5cb4'),
				throat_extent: 0.25,
				resolution: 9
			},
			receptacle: { segments: 8, height: 0.3 }
		}),
		inflorescence: inflorescence({
			pattern: 'Raceme',
			branch_count: 28,
			branches_per_node: 2,
			rotation_angle: 90,
			peduncle_length: 3.5,
			internode_bottom: 0.72,
			internode_top: 0.36,
			angle_bottom: 66,
			angle_top: 25,
			branch_length_bottom: 0.1,
			branch_length_top: 0.05,
			flower_size_bottom: 1,
			flower_size_top: 0.4,
			age_distribution: 0.86,
			stem_width: 0.13,
			stem_color: hex('#7d6a48'),
			leaves: leaves({
				petiole: 0.3,
				count: 4,
				per_node: 2,
				start: 0.02,
				end: 0.2,
				angle: 65,
				rotation_angle: 90,
				shape: { length: 4, width: 3.1, heart: 0.16, base_width: 0.8, widest: 0.28 }
			}),
			sub: inflorescence({
				pattern: 'Raceme',
				branch_count: 20,
				branches_per_node: 4,
				rotation_angle: 45,
				peduncle_length: 0.55,
				internode_bottom: 0.42,
				internode_top: 0.3,
				angle_bottom: 72,
				angle_top: 35,
				branch_length_bottom: 0.16,
				branch_length_top: 0.08,
				flower_size_bottom: 0.4,
				flower_size_top: 0.3,
				stem_width: 0.05,
				stem_color: hex('#8c7060')
			})
		})
	},
	agapanthus: {
		name: 'Agapanthus',
		species: 'Agapanthus africanus',
		group: 'Inflorescences',
		flower: build({
			bud: hex('#3b50c4'),
			petals: [ring(6, 0.6, 32)],
			stamens: [ring(6, 0.25, 16)],
			pistils: center,
			petal: {
				length: 3,
				width: 1,
				base_width: 0.5,
				widest: 0.62,
				tip_sharpness: 0.2,
				curl: -0.12,
				tip_curl: -0.36,
				cup: 0.15,
				color: hex('#5e74e4'),
				color_base: hex('#c3cdfb'),
				color_vein: hex('#3246b8'),
				resolution: 10
			},
			stamen: {
				filament_length: 2,
				curl: 0.12,
				color: hex('#b8c3f6'),
				anther_color: hex('#4a4a7a')
			},
			pistil: { length: 2.1, color: hex('#b8c3f6'), stigma_radius: 0.05 },
			receptacle: { height: 0.5 }
		}),
		inflorescence: inflorescence({
			pattern: 'Umbel',
			branch_count: 32,
			peduncle_length: 13,
			angle_bottom: 112,
			angle_top: 0,
			branch_length_bottom: 2.4,
			branch_length_top: 2.6,
			flower_size_bottom: 0.56,
			flower_size_top: 0.45,
			age_distribution: 0.74,
			stem_width: 0.16,
			leaves: leaves({
				petiole: 0,
				count: 7,
				start: 0,
				end: 0.01,
				angle: 32,
				top_scale: 0.8,
				shape: { length: 7.5, width: 0.95, base_width: 0.7, curl: -0.6, crease: 0.3 }
			})
		})
	},
	yarrow: {
		name: 'Yarrow',
		species: 'Achillea filipendulina',
		group: 'Inflorescences',
		flower: build({
			// Tiny flower heads, not single flowers.
			petals: [ring(5, 0.7, 86)],
			stamens: [spiral(6, [0, 0.55], [0, 30])],
			petal: {
				length: 0.75,
				width: 0.9,
				base_width: 0.5,
				widest: 0.6,
				tip_sharpness: 0,
				tip_width: 0.5,
				color: hex('#f5c31e'),
				resolution: 5
			},
			stamen: {
				filament_length: 0.2,
				filament_radius: 0.05,
				anther_length: 0.2,
				anther_width: 0.42,
				segments: 3,
				color: hex('#e8ac12'),
				anther_color: hex('#f8d340')
			},
			receptacle: {
				height: 0.8,
				bulge_radius: 0.55,
				top_radius: 0.5,
				dome: 0.15,
				segments: 8,
				color: hex('#d9a81c')
			}
		}),
		inflorescence: inflorescence({
			pattern: 'Corymb',
			branch_count: 26,
			peduncle_length: 8,
			internode_bottom: 0.16,
			internode_top: 0.05,
			angle_bottom: 40,
			angle_top: 8,
			branch_length_bottom: 3.2,
			branch_length_top: 1.6,
			flower_size_bottom: 1,
			flower_size_top: 0.9,
			tropism: 0.7,
			dome: 0.3,
			age_distribution: 1,
			stem_width: 0.12,
			stem_color: hex('#7f9670'),
			sub: inflorescence({
				pattern: 'Corymb',
				branch_count: 20,
				peduncle_length: 0.1,
				internode_bottom: 0.05,
				internode_top: 0.02,
				angle_bottom: 62,
				angle_top: 3,
				branch_length_bottom: 0.78,
				branch_length_top: 0.3,
				flower_size_bottom: 0.32,
				flower_size_top: 0.32,
				tropism: 0.7,
				stem_width: 0.04,
				stem_color: hex('#7f9670')
			}),
			leaves: leaves({
				petiole: 0.12,
				leaflets: 23,
				count: 7,
				start: 0.03,
				end: 0.6,
				angle: 42,
				shape: {
					length: 0.8,
					width: 0.24,
					base_width: 0.08,
					resolution: 5,
					color: hex('#7a9668')
				}
			})
		})
	},
	blazingStar: {
		name: 'Prairie blazing star',
		species: 'Liatris spicata',
		group: 'Inflorescences',
		flower: build({
			// Feathery heads: long thin styles.
			stamens: [spiral(22, [0.1, 0.8], [6, 42])],
			sepals: [ring(6, 0.7, 14)],
			stamen: {
				filament_length: 2.7,
				filament_radius: 0.035,
				tip_curl: -0.25,
				anther_length: 0.25,
				anther_width: 0.1,
				segments: 4,
				color: hex('#c86fd6'),
				anther_color: hex('#e3a6ea')
			},
			sepal: { length: 0.9, width: 0.45, resolution: 5, color: hex('#7a5a78') },
			receptacle: { height: 0.6, bulge_radius: 0.36, top_radius: 0.3, segments: 8 }
		}),
		inflorescence: inflorescence({
			pattern: 'Spike',
			branch_count: 95,
			peduncle_length: 6,
			internode_bottom: 0.16,
			internode_top: 0.08,
			angle_bottom: 74,
			angle_top: 30,
			flower_size_bottom: 0.44,
			flower_size_top: 0.4,
			// Unusual: the top flowers open first.
			top_first: true,
			age_distribution: 0.62,
			stem_width: 0.13,
			leaves: leaves({
				petiole: 0,
				count: 26,
				start: 0,
				end: 0.36,
				angle: 48,
				top_scale: 0.4,
				shape: { length: 4, width: 0.3, base_width: 0.2, curl: -0.35, resolution: 6 }
			})
		})
	}
} satisfies Record<string, Preset>;
