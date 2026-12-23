/** Runs the WASM generator outside the main thread. */

import init, { generate } from '$lib/wasm/floraison';
import wasmUrl from '$lib/wasm/floraison_bg.wasm?url';

/** Mesh buffers in the layout that Three.js needs. */
export interface MeshArrays {
	positions: Float32Array;
	normals: Float32Array;
	uvs: Float32Array;
	colors: Float32Array;
	/** Surface kind of each vertex. */
	surfaces: Uint8Array;
	indices: Uint32Array;
}

export type WorkerReply = { mesh: MeshArrays; milliseconds: number } | { error: string };

// The explicit URL keeps the base path of GitHub Pages.
const ready = init({ module_or_path: wasmUrl });

self.onmessage = async ({ data }: MessageEvent<string>) => {
	try {
		await ready;
		const start = performance.now();
		const result = generate(data);
		const mesh: MeshArrays = {
			positions: result.positions(),
			normals: result.normals(),
			uvs: result.uvs(),
			colors: result.colors(),
			surfaces: result.surfaces(),
			indices: result.indices()
		};
		result.free();
		const reply: WorkerReply = { mesh, milliseconds: performance.now() - start };
		self.postMessage(reply, { transfer: Object.values(mesh).map((a) => a.buffer) });
	} catch (error) {
		const reply: WorkerReply = { error: error instanceof Error ? error.message : String(error) };
		self.postMessage(reply);
	}
};
