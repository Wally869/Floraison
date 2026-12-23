import { describe, expect, it } from 'vitest';
import type { MeshArrays } from '$lib/workers/generation.worker';
import { refine } from './organs';

/** A grid of `cols` x `rows` cells on `point(u, v)`. */
function grid(cols: number, rows: number, point: (u: number, v: number) => number[]): MeshArrays {
	const [positions, normals, uvs, colors, indices]: number[][] = [[], [], [], [], []];
	for (let r = 0; r <= rows; r++) {
		for (let c = 0; c <= cols; c++) {
			positions.push(...point(c / cols, r / rows));
			normals.push(0, 0, 1);
			uvs.push(c / cols, r / rows);
			colors.push(1, 0, 0);
			if (c < cols && r < rows) {
				const i = r * (cols + 1) + c;
				indices.push(i, i + 1, i + cols + 2, i, i + cols + 2, i + cols + 1);
			}
		}
	}
	return {
		positions: Float32Array.from(positions),
		normals: Float32Array.from(normals),
		uvs: Float32Array.from(uvs),
		colors: Float32Array.from(colors),
		surfaces: new Uint8Array(positions.length / 3).fill(1),
		indices: Uint32Array.from(indices)
	} as MeshArrays;
}

/** `b` after `a`, as the generator does it. */
function join(a: MeshArrays, b: MeshArrays): MeshArrays {
	const offset = a.positions.length / 3;
	const both = (x: Float32Array, y: Float32Array) => Float32Array.from([...x, ...y]);
	return {
		positions: both(a.positions, b.positions),
		normals: both(a.normals, b.normals),
		uvs: both(a.uvs, b.uvs),
		colors: both(a.colors, b.colors),
		surfaces: Uint8Array.from([...a.surfaces, ...b.surfaces]),
		indices: Uint32Array.from([...a.indices, ...[...b.indices].map((i) => i + offset)])
	} as MeshArrays;
}

const sheet = grid(4, 6, (u, v) => [u, 2 * v, 0]);
const tube = grid(8, 3, (u, v) => [Math.cos(2 * Math.PI * u), v, Math.sin(2 * Math.PI * u)]);

describe('refine', () => {
	it('gives each organ its own number and its ratio', () => {
		const { organs } = refine(join(sheet, tube));
		const last = organs.length - 2;
		expect(organs[0]).not.toBe(organs[last]);
		expect(organs[1]).toBeCloseTo(0.5);
		expect(organs[last + 1]).toBeLessThan(0);
	});

	it('makes a tube rounder and keeps it closed', () => {
		const fine = refine(tube);
		expect(fine.indices.length).toBeGreaterThan(4 * tube.indices.length);
		for (let i = 0; i < fine.positions.length; i += 3) {
			const radius = Math.hypot(fine.positions[i], fine.positions[i + 2]);
			expect(Math.abs(radius - 1)).toBeLessThan(0.02);
		}
		const cols = fine.uvs.findIndex((u, i) => i % 2 === 0 && u === 1) / 2;
		for (let k = 0; k < 3; k++) expect(fine.positions[k]).toBeCloseTo(fine.positions[3 * cols + k]);
	});

	it('does not change a part that is not a grid', () => {
		const bark = grid(1, 1, (u, v) => [u, v, 0]);
		bark.uvs.fill(0.3);
		const fine = refine(
			join(sheet, { ...bark, uvs: Float32Array.from([0, 0, 0.3, 0.7, 0.2, 0.4, 0.1, 0.9]) })
		);
		expect([...fine.positions.slice(-12)]).toEqual([...bark.positions]);
		const vertices = fine.positions.length / 3;
		expect(Math.max(...fine.indices)).toBe(vertices - 1);
	});
});
