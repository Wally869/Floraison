/**
 * Finer geometry for close views.
 *
 * Each petal, leaf, stem and anther is a grid of vertices that starts at uv
 * (0, 0). This finds the grids again, puts a smooth surface through their
 * points (Catmull-Rom), and gives each organ its own random number and ratio,
 * so that its pattern has a natural scale.
 */

import type { MeshArrays } from '$lib/workers/generation.worker';

export interface FineMesh extends MeshArrays {
	/** For each vertex: random number, and width / length (negative for a closed tube). */
	organs: Float32Array;
}

interface Grid {
	start: number;
	end: number;
	/** 0 if the part is not a grid, as the bark of a tree. */
	cols: number;
	rows: number;
	closed: boolean;
	ratio: number;
	factor: number;
}

const MAX_TRIANGLES = 300_000;
const MAX_FACTOR = 4;
const MAX_CELLS = 56;

function findGrids({ positions, uvs }: MeshArrays): Grid[] {
	const count = positions.length / 3;
	const distance = (a: number, b: number) =>
		Math.hypot(
			positions[3 * a] - positions[3 * b],
			positions[3 * a + 1] - positions[3 * b + 1],
			positions[3 * a + 2] - positions[3 * b + 2]
		);
	const isStart = (i: number) => uvs[2 * i] === 0 && uvs[2 * i + 1] === 0;
	const grids: Grid[] = [];
	for (let start = 0; start < count; ) {
		let end = start + 1;
		while (end < count && !isStart(end)) end++;
		let cols = 0;
		while (start + cols + 1 < end && uvs[2 * (start + cols + 1)] > uvs[2 * (start + cols)]) cols++;
		const stride = cols + 1;
		const rows = (end - start) / stride - 1;
		const last = end - 1;
		const regular =
			cols > 0 &&
			rows > 0 &&
			Number.isInteger(rows) &&
			uvs[2 * last] === 1 &&
			uvs[2 * last + 1] === 1 &&
			uvs[2 * (start + cols)] === 1;
		let [width, length, gap] = [0, 0, 0];
		for (let row = 0; regular && row <= rows; row++) {
			const first = start + row * stride;
			let across = 0;
			for (let col = 0; col < cols; col++) across += distance(first + col, first + col + 1);
			if (across > width) {
				width = across;
				gap = distance(first, first + cols);
			}
			if (row > 0) length += distance(first + (cols >> 1), first - stride + (cols >> 1));
		}
		grids.push({
			start,
			end,
			cols: regular ? cols : 0,
			rows: regular ? rows : 0,
			closed: gap < 0.02 * width,
			ratio: Math.min(Math.max(width / Math.max(length, 1e-6), 0.02), 20),
			factor: 1
		});
		start = end;
	}
	return grids;
}

/** Weights of the 4 points around `t`, which is between the middle two. */
const catmullRom = (t: number) => [
	0.5 * (-t + 2 * t * t - t * t * t),
	0.5 * (2 - 5 * t * t + 3 * t * t * t),
	0.5 * (t + 4 * t * t - 3 * t * t * t),
	0.5 * (-t * t + t * t * t)
];
const linear = (t: number) => [0, 1 - t, t, 0];

export function refine(mesh: MeshArrays): FineMesh {
	const grids = findGrids(mesh);
	const wanted = Math.floor(Math.sqrt(MAX_TRIANGLES / (mesh.indices.length / 3)));
	const factor = Math.min(Math.max(wanted, 1), MAX_FACTOR);
	let vertices = 0;
	for (const g of grids) {
		if (g.cols) {
			const most = Math.floor(MAX_CELLS / Math.min(g.cols, g.rows));
			g.factor = Math.max(1, Math.min(factor, most));
			vertices += (g.cols * g.factor + 1) * (g.rows * g.factor + 1);
		} else vertices += g.end - g.start;
	}

	const fine: FineMesh = {
		positions: new Float32Array(3 * vertices),
		normals: new Float32Array(3 * vertices),
		uvs: new Float32Array(2 * vertices),
		colors: new Float32Array(3 * vertices),
		surfaces: new Uint8Array(vertices),
		organs: new Float32Array(2 * vertices),
		indices: new Uint32Array(0)
	};
	const indices: number[] = [];
	const gridOf = new Uint32Array(mesh.positions.length / 3);
	const shift = new Int32Array(grids.length);
	let out = 0;
	let seed = 0.5;

	grids.forEach((g, index) => {
		// The golden ratio gives neighbors very different numbers.
		seed = (seed + 0.6180339887) % 1;
		const first = out;
		gridOf.fill(index, g.start, g.end);
		shift[index] = first - g.start;
		if (g.factor === 1) {
			fine.positions.set(mesh.positions.subarray(3 * g.start, 3 * g.end), 3 * out);
			fine.normals.set(mesh.normals.subarray(3 * g.start, 3 * g.end), 3 * out);
			fine.colors.set(mesh.colors.subarray(3 * g.start, 3 * g.end), 3 * out);
			fine.uvs.set(mesh.uvs.subarray(2 * g.start, 2 * g.end), 2 * out);
			fine.surfaces.set(mesh.surfaces.subarray(g.start, g.end), out);
			out += g.end - g.start;
		} else {
			const [cols, rows] = [g.cols * g.factor, g.rows * g.factor];
			const source = (col: number, row: number) => {
				const c = g.closed ? (col + g.cols) % g.cols : Math.min(Math.max(col, 0), g.cols);
				return g.start + Math.min(Math.max(row, 0), g.rows) * (g.cols + 1) + c;
			};
			for (let row = 0; row <= rows; row++) {
				const r = Math.min(Math.floor(row / g.factor), g.rows - 1);
				const rowT = row / g.factor - r;
				const [rowCurve, rowLine] = [catmullRom(rowT), linear(rowT)];
				for (let col = 0; col <= cols; col++, out++) {
					const c = Math.min(Math.floor(col / g.factor), g.cols - 1);
					const colT = col / g.factor - c;
					const [colCurve, colLine] = [catmullRom(colT), linear(colT)];
					for (let j = 0; j < 4; j++) {
						for (let i = 0; i < 4; i++) {
							const from = 3 * source(c + i - 1, r + j - 1);
							const curve = rowCurve[j] * colCurve[i];
							const line = rowLine[j] * colLine[i];
							for (let k = 0; k < 3; k++) {
								fine.positions[3 * out + k] += curve * mesh.positions[from + k];
								fine.normals[3 * out + k] += line * mesh.normals[from + k];
								fine.colors[3 * out + k] += line * mesh.colors[from + k];
							}
						}
					}
					fine.uvs[2 * out] = col / cols;
					fine.uvs[2 * out + 1] = row / rows;
				}
			}
			fine.surfaces.fill(mesh.surfaces[g.start], first, out);
			for (let row = 0; row < rows; row++) {
				for (let col = 0; col < cols; col++) {
					const a = first + row * (cols + 1) + col;
					const d = a + cols + 1;
					indices.push(a, a + 1, d + 1, a, d + 1, d);
				}
			}
		}
		for (let i = first; i < out; i++) {
			fine.organs[2 * i] = seed;
			fine.organs[2 * i + 1] = g.closed ? -g.ratio : g.ratio;
		}
	});

	// Parts that did not change keep their triangles.
	for (let i = 0; i < mesh.indices.length; i += 3) {
		const grid = gridOf[mesh.indices[i]];
		if (grids[grid].factor > 1) continue;
		for (let k = 0; k < 3; k++) indices.push(mesh.indices[i + k] + shift[grid]);
	}
	fine.indices = Uint32Array.from(indices);
	return fine;
}
