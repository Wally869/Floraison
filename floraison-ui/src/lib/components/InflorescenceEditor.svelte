<script lang="ts">
	import { camera } from '$lib/state.svelte';
	import {
		ageFields,
		layerFields,
		leafFields,
		ringFields,
		sketchFields,
		naturalFields,
		patternNames,
		petalFields,
		stemFields
	} from '$lib/fields';
	import {
		flowerCount,
		flowerRing,
		inflorescence,
		leaves,
		petal,
		type FlowerParams,
		type InflorescenceParams
	} from '$lib/params';
	import { copy } from '$lib/state.svelte';
	import AxisSketch from './AxisSketch.svelte';
	import Fields from './Fields.svelte';
	import Self from './InflorescenceEditor.svelte';
	import Section from './Section.svelte';

	/** `level` 0 is the main axis. The generator accepts 3 levels. */
	let {
		params,
		flower,
		level = 0
	}: { params: InflorescenceParams; flower: FlowerParams; level?: number } = $props();

	/** How the flowers are shared between the parts. */
	const total = $derived.by(() => {
		const ring = params.rings.reduce((sum, r) => sum + r.count, 0);
		const main = flowerCount({ ...params, rings: [] });
		const parts = [params.sub ? `${main} in the clusters` : `${main} on the branches`];
		if (ring) parts.push(`${ring} in rings`);
		return `About ${main + ring} flowers: ${parts.join(', ')}.`;
	});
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
{#if level === 0 && (params.sub || params.rings.length)}
	<p class="my-1.5 text-[11px] text-gray-500">{total}</p>
{/if}
<Fields target={params} fields={layerFields(params.pattern, level, params.sub !== null)} />

{#if level < 2}
	<Section
		title={level === 0 ? 'Second layer: clusters' : 'Third layer'}
		open={params.sub !== null}
		enabled={params.sub !== null}
		ontoggle={(on) =>
			(params.sub = on
				? inflorescence({ branch_count: 8, peduncle_length: 0.5, stem_width: 0.04 })
				: null)}
	>
		{#if params.sub}
			<Self params={params.sub} {flower} level={level + 1} />
		{/if}
	</Section>
{/if}

{#each params.rings as ring, i (ring)}
	<Section title={params.rings.length > 1 ? `Ring of flowers ${i + 1}` : 'Ring of flowers'} open>
		<Fields target={ring} fields={ringFields} />
		<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
			Different flower
			<input
				type="checkbox"
				class="accent-rose-700"
				checked={ring.flower !== null}
				onchange={(e) => (ring.flower = e.currentTarget.checked ? copy(flower) : null)}
			/>
		</label>
		{#if ring.flower}
			<p class="text-[11px] text-gray-500">
				To change it, select “Ring” in the list of flowers at the top.
			</p>
		{/if}
		<button class="text-xs text-rose-700 underline" onclick={() => params.rings.splice(i, 1)}>
			Remove this ring
		</button>
	</Section>
{/each}
<button
	class="my-1 w-full rounded border border-gray-300 bg-white px-2 py-1 text-xs hover:bg-gray-100"
	title="A circle of flowers with its own count, distance and size"
	onclick={() => params.rings.push(flowerRing())}
>
	+ Add a ring of flowers
</button>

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
