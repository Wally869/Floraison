<script lang="ts">
	import { blossomFields, crownNames, petalFields, treeFields } from '$lib/fields';
	import type { TreeParams } from '$lib/params';
	import Fields from './Fields.svelte';
	import Section from './Section.svelte';
	import Slider from './Slider.svelte';

	let { params }: { params: TreeParams } = $props();
</script>

<p class="my-1 text-[11px] text-gray-500">
	Branches carry the flower. With an inflorescence, they carry the inflorescence.
</p>
<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
	Crown
	<select class="rounded border border-gray-300 px-1 py-0.5" bind:value={params.crown}>
		{#each Object.entries(crownNames) as [id, name] (id)}
			<option value={id}>{name}</option>
		{/each}
	</select>
</label>
<Slider label="Seed" min={1} max={9999} step={1} bind:value={params.seed} />
<Fields target={params} fields={blossomFields} />
<Section title="Branches">
	<Fields target={params} fields={treeFields} />
</Section>
<Section title="Tree leaves">
	<Slider label="Count" min={0} max={3000} step={10} bind:value={params.leaf_count} />
	<Slider label="Leaf stalk" min={0} max={1} step={0.01} bind:value={params.petiole} />
	<Slider label="Leaflets" min={1} max={31} step={1} bind:value={params.leaflets} />
	<Slider label="Leaflet fan" min={0} max={1} step={0.01} bind:value={params.leaflet_fan} />
	<Fields target={params.leaf} fields={petalFields} />
</Section>
