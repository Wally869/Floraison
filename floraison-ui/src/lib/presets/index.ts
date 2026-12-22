import type { PlantParams } from '../params';
import type { Preset } from './build';
import { singleFlowers } from './flowers';
import { inflorescences } from './inflorescences';
import { trees } from './trees';

export type { Preset } from './build';

export const presets = { ...singleFlowers, ...inflorescences, ...trees };
export type PresetId = keyof typeof presets;

/** Presets by group, in display order. */
export const presetGroups = Object.entries(presets as Record<PresetId, Preset>).reduce(
	(groups, [id, preset]) => {
		const list = groups.get(preset.group) ?? [];
		groups.set(preset.group, [...list, { id: id as PresetId, name: preset.name }]);
		return groups;
	},
	new Map<Preset['group'], { id: PresetId; name: string }[]>()
);

/** All presets in the order of the list in the UI. */
export const presetIds = [...presetGroups.values()].flat().map((p) => p.id);

/** An independent copy of the parameters of a preset. */
export const presetParams = (id: PresetId): PlantParams => {
	const p: Preset = presets[id];
	return structuredClone({
		flowers: [...(p.younger ?? []), p.flower],
		inflorescence: p.inflorescence ?? null,
		tree: p.tree ?? null
	});
};
