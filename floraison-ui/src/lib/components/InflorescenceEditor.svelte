<script lang="ts">
	import { camera } from '$lib/state.svelte';
	import {
		ageFields,
		leafFields,
		sketchFields,
		naturalFields,
		patternFields,
		patternNames,
		petalFields,
		stemFields
	} from '$lib/fields';
	import { inflorescence, leaves, petal, type InflorescenceParams } from '$lib/params';
	import AxisSketch from './AxisSketch.svelte';
	import Fields from './Fields.svelte';
	import Self from './InflorescenceEditor.svelte';
	import Section from './Section.svelte';

	/** `level` 0 is the main axis. The generator accepts 3 levels. */
	let { params, level = 0 }: { params: InflorescenceParams; level?: number } = $props();
</script>

<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
	Pattern
	<select class="rounded border border-gray-300 px-1 py-0.5" bind:value={params.pattern}>
		{#each Object.entries(patternNames) as [id, name] (id)}
			<option value={id}>{name}</option>
		{/each}
	</select>
</label>
{#if level === 0}
	<Fields target={params} fields={ageFields} />
	<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
		Top flowers open first
		<input type="checkbox" bind:checked={params.top_first} />
	</label>
{/if}
<Fields target={params} fields={patternFields[params.pattern]} />

<Section title="Natural variation">
	<Fields target={params} fields={naturalFields} />
</Section>
<Section title="Stem">
	<Fields target={params} fields={stemFields} />
	<AxisSketch
		bind:stroke={params.axis_stroke}
		ondraw={() => (params.axis_angle = Math.round(camera.azimuth))}
	/>
	{#if params.axis_stroke.length}
		<Fields target={params} fields={sketchFields} />
	{/if}
</Section>
<Section
	title="Leaves"
	enabled={params.leaves !== null}
	ontoggle={(on) => (params.leaves = on ? leaves() : null)}
>
	{#if params.leaves}
		<Fields target={params.leaves} fields={leafFields} />
		<Fields target={params.leaves.shape} fields={petalFields} />
	{/if}
</Section>
<Section
	title="Bracts"
	enabled={params.bract !== null}
	ontoggle={(on) =>
		(params.bract = on ? petal({ length: 1.5, width: 0.6, color: [0.35, 0.55, 0.25] }) : null)}
>
	{#if params.bract}
		<Fields target={params.bract} fields={petalFields} />
	{/if}
</Section>
{#if level < 2}
	<Section
		title="Compound: inflorescence on each branch"
		enabled={params.sub !== null}
		ontoggle={(on) =>
			(params.sub = on
				? inflorescence({ branch_count: 8, peduncle_length: 0.5, stem_width: 0.04 })
				: null)}
	>
		{#if params.sub}
			<Self params={params.sub} level={level + 1} />
		{/if}
	</Section>
{/if}
