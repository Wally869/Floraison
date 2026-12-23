import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import {
	flower,
	flowerCount,
	flowerRing,
	inflorescence,
	leaves,
	petal,
	tree,
	tube,
	type PlantParams
} from './params';
import { presetParams, presets, type PresetId } from './presets';
import { seeded } from './utils/rng';
import { randomPlant, varyPlant } from './utils/random';
import { default_params, generate, initSync } from './wasm/floraison';

function check(params: PlantParams) {
	const mesh = generate(JSON.stringify(params));
	const positions = mesh.positions();
	const indices = mesh.indices();
	const result = {
		triangles: indices.length / 3,
		finite: positions.every(Number.isFinite) && mesh.normals().every(Number.isFinite),
		inRange: indices.every((i) => i < positions.length / 3)
	};
	mesh.free();
	return result;
}

/** All number and null values rounded, because Rust has 32-bit floats. */
const rounded = (value: unknown) =>
	JSON.parse(JSON.stringify(value, (_, v) => (typeof v === 'number' ? +v.toFixed(4) : v)));

beforeAll(() => {
	const module = readFileSync(new URL('./wasm/floraison_bg.wasm', import.meta.url));
	initSync({ module });
});

describe('parameters', () => {
	it('has the same defaults as Rust', () => {
		const ours: PlantParams = {
			flowers: [flower({ tube: tube() })],
			inflorescence: inflorescence({
				leaves: leaves(),
				bract: petal(),
				sub: inflorescence(),
				rings: [flowerRing()]
			}),
			tree: tree()
		};
		expect(rounded(ours)).toEqual(rounded(JSON.parse(default_params())));
	});
});

describe('presets', () => {
	it.each(Object.keys(presets) as PresetId[])('%s gives a valid mesh', (id) => {
		const { triangles, finite, inRange } = check(presetParams(id));
		expect(finite && inRange).toBe(true);
		expect(triangles).toBeGreaterThan(500);
		// More than this is slow on a phone.
		expect(triangles).toBeLessThan(400_000);
	});
});

describe('random plants', () => {
	it('are valid for many seeds', () => {
		for (let seed = 0; seed < 150; seed++) {
			const { triangles, finite } = check(randomPlant(seeded(seed)));
			expect(finite && triangles > 100, `seed ${seed}`).toBe(true);
		}
	}, 40_000);

	it('can put any preset on a tree', () => {
		for (const id of ['rose', 'orchid', 'foxglove', 'astilbe'] as const) {
			const { triangles, finite } = check({ ...presetParams(id), tree: tree() });
			expect(finite && triangles < 1_500_000, `${id}: ${triangles}`).toBe(true);
		}
	});

	it('counts the flowers of each layer', () => {
		const sub = inflorescence({ branch_count: 10 });
		const rings = [flowerRing({ count: 7 })];
		const p = inflorescence({ branch_count: 5, sub, rings });
		expect(flowerCount(p)).toBe(57);
		// The clusters go from 10 flowers to 5.
		expect(flowerCount({ ...p, rings: [], sub_count_top: 0.5 })).toBeCloseTo(38, -1);
	});

	it('vary a preset but keep its structure', () => {
		const base = presetParams('foxglove');
		const varied = varyPlant(base, seeded(1));
		expect(varied).not.toEqual(base);
		expect(varied.inflorescence?.pattern).toBe('Raceme');
		expect(check(varied).finite).toBe(true);
	});
});
