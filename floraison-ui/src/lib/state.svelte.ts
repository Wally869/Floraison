/** Application state. */

import type { PlantParams } from './params';
import { presetIds, presetParams, type PresetId } from './presets';
import { randomPlant, varyPlant } from './utils/random';

/** Plain copy of a part of the state. The type of `$state.snapshot` loses tuples. */
export const copy = <T>(value: T): T => $state.snapshot(value) as T;

const HISTORY_LIMIT = 60;
/** Changes that follow each other faster than this are one undo step. */
const MERGE_MS = 600;

interface Snapshot {
	json: string;
	source: PresetId | 'random';
	original: string;
}

class PlantState {
	/** The generator input. The UI edits it in place. */
	params: PlantParams = $state(presetParams('lily'));
	/** The preset or the action that the parameters come from. */
	source: PresetId | 'random' = $state('lily');
	/** Increases when the camera must show the complete model again. */
	revision = $state(0);
	private original = $state(JSON.stringify(presetParams('lily')));
	modified = $derived(JSON.stringify(this.params) !== this.original);

	private past: Snapshot[] = $state.raw([]);
	private future: Snapshot[] = $state.raw([]);
	private current: Snapshot | null = null;
	private lastChange = 0;
	canUndo = $derived(this.past.length > 0);
	canRedo = $derived(this.future.length > 0);

	private replace(params: PlantParams, source: PresetId | 'random') {
		this.params = params;
		this.source = source;
		this.original = JSON.stringify(params);
		this.revision += 1;
		this.lastChange = 0;
	}

	load(id: PresetId) {
		this.replace(presetParams(id), id);
	}

	/** Load the next (+1) or the previous (-1) preset. */
	step(direction: 1 | -1) {
		const index = presetIds.indexOf(this.source as PresetId);
		const from = index < 0 && direction < 0 ? 0 : index;
		this.load(presetIds[(from + direction + presetIds.length) % presetIds.length]);
	}

	randomize() {
		this.replace(randomPlant(), 'random');
	}

	/** Another individual of the same species. */
	vary() {
		this.params = varyPlant(copy(this.params));
		this.lastChange = 0;
	}

	/** Undo all changes since the last load. */
	reset() {
		this.params = JSON.parse(this.original);
		this.lastChange = 0;
	}

	/** Put the current state in the history. Call it after each change. */
	record(json: string) {
		if (json === this.current?.json) return;
		const now = performance.now();
		if (this.current && now - this.lastChange > MERGE_MS) {
			this.past = [...this.past, this.current].slice(-HISTORY_LIMIT);
		}
		this.future = [];
		this.lastChange = now;
		this.current = { json, source: this.source, original: this.original };
	}

	private restore(snapshot: Snapshot) {
		this.current = snapshot;
		this.params = JSON.parse(snapshot.json);
		if (this.original !== snapshot.original) this.revision += 1;
		this.source = snapshot.source;
		this.original = snapshot.original;
		this.lastChange = 0;
	}

	undo() {
		const last = this.past.at(-1);
		if (!last || !this.current) return;
		this.past = this.past.slice(0, -1);
		this.future = [...this.future, this.current];
		this.restore(last);
	}

	redo() {
		const next = this.future.at(-1);
		if (!next || !this.current) return;
		this.future = this.future.slice(0, -1);
		this.past = [...this.past, this.current];
		this.restore(next);
	}
}

export const plant = new PlantState();

/** In degrees. A sun on the horizon would give shadows without an end. */
export const MIN_SUN_HEIGHT = 8;

export interface SunPlace {
	/** Around the plant. 0 = in front, 90 = on the right. */
	angle: number;
	/** Above the horizon. 90 = overhead. */
	height: number;
}

/** Where the camera is, in degrees around the plant. 0 = in front. Not reactive. */
export const camera = { azimuth: 0 };

export interface ViewerSettings {
	style: 'stylized' | 'realistic';
	/** Blurred garden behind the plant. Realistic style only. */
	garden: boolean;
	/** Depth of field, 0 to 1. Realistic style only. */
	depthBlur: number;
	showAxes: boolean;
	wireframe: boolean;
	shadows: boolean;
	backgroundColor: string;
	/** Each style has its own sun. */
	sun: Record<ViewerSettings['style'], SunPlace>;
	exposure: number;
	ambientIntensity: number;
	skyColor: string;
	groundColor: string;
	directionalIntensity: number;
	directionalColor: string;
}

const isMobile = () =>
	typeof navigator !== 'undefined' && /Android|iPhone|iPad|iPod|Mobi/i.test(navigator.userAgent);

export const viewerSettings: ViewerSettings = $state({
	style: 'stylized',
	garden: true,
	depthBlur: 0,
	showAxes: false,
	wireframe: false,
	shadows: !isMobile(),
	backgroundColor: '#714B4B',
	sun: {
		stylized: { angle: 36, height: 49 },
		// Behind the plant and to the side, so that the petals glow.
		realistic: { angle: 236, height: 42 }
	},
	exposure: 1,
	ambientIntensity: 1.8,
	skyColor: '#eaf3ff',
	groundColor: '#a08c78',
	directionalIntensity: 2.4,
	directionalColor: '#ffffff'
});
