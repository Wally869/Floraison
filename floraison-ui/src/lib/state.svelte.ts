/** Application state. */

import type { PlantParams } from './params';
import { presetParams, type PresetId } from './presets';
import { randomPlant, varyPlant } from './utils/random';

/** Plain copy of a part of the state. The type of `$state.snapshot` loses tuples. */
export const copy = <T>(value: T): T => $state.snapshot(value) as T;

class PlantState {
	/** The generator input. The UI edits it in place. */
	params: PlantParams = $state(presetParams('lily'));
	/** The preset or the action that the parameters come from. */
	source: PresetId | 'random' = $state('lily');
	/** Increases when the camera must show the complete model again. */
	revision = $state(0);
	private original = $state(JSON.stringify(presetParams('lily')));
	modified = $derived(JSON.stringify(this.params) !== this.original);

	private replace(params: PlantParams, source: PresetId | 'random') {
		this.params = params;
		this.source = source;
		this.original = JSON.stringify(params);
		this.revision += 1;
	}

	load(id: PresetId) {
		this.replace(presetParams(id), id);
	}

	randomize() {
		this.replace(randomPlant(), 'random');
	}

	/** Another individual of the same species. */
	vary() {
		this.params = varyPlant(copy(this.params));
	}

	/** Undo all changes since the last load. */
	reset() {
		this.params = JSON.parse(this.original);
	}
}

export const plant = new PlantState();

export interface ViewerSettings {
	showAxes: boolean;
	wireframe: boolean;
	shadows: boolean;
	backgroundColor: string;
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
	showAxes: false,
	wireframe: false,
	shadows: !isMobile(),
	backgroundColor: '#714B4B',
	exposure: 1,
	ambientIntensity: 1.8,
	skyColor: '#eaf3ff',
	groundColor: '#a08c78',
	directionalIntensity: 2.4,
	directionalColor: '#ffffff'
});
