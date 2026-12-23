<script lang="ts">
	import {
		budFields,
		jitterFields,
		petalFields,
		pistilFields,
		receptacleFields,
		stamenFields,
		tubeFields
	} from '$lib/fields';
	import { inflorescence, tree, tube, type FlowerParams } from '$lib/params';
	import { presetGroups, presets, type PresetId } from '$lib/presets';
	import { copy, plant } from '$lib/state.svelte';
	import Fields from './Fields.svelte';
	import FloralDiagram from './FloralDiagram.svelte';
	import InflorescenceEditor from './InflorescenceEditor.svelte';
	import Section from './Section.svelte';
	import TreeEditor from './TreeEditor.svelte';
	import WhorlList from './WhorlList.svelte';

	let { open = false }: { open?: boolean } = $props();

	let selected = $state(0);
	const flowers = $derived(plant.params.flowers);
	/** The rings that have their own flower, at all levels. */
	const rings = $derived.by(() => {
		const found: FlowerParams[] = [];
		for (let level = plant.params.inflorescence; level; level = level.sub) {
			for (const ring of level.rings) if (ring.flower) found.push(ring.flower);
		}
		return found;
	});
	const models = $derived([...flowers, ...rings]);
	const model = $derived(Math.min(selected, models.length - 1));
	const flower = $derived(models[model]);
	const diagram = $derived(flower.diagram);

	const button =
		'flex-1 rounded border border-gray-300 bg-white px-2 py-1 text-sm hover:bg-gray-100 disabled:opacity-40';

	const arrow =
		'w-9 shrink-0 rounded border border-gray-300 bg-white text-xl leading-none text-gray-800 hover:bg-gray-100';

	function addModel() {
		// A copy of the current one, one step older.
		const last = Math.min(model, flowers.length - 1);
		flowers.splice(last + 1, 0, copy(flowers[last]));
		selected = last + 1;
	}
</script>

<aside
	class="fixed inset-y-0 left-0 z-50 w-80 overflow-y-auto bg-gray-50 p-4 shadow-lg transition-transform md:static md:translate-x-0"
	class:-translate-x-full={!open}
>
	<h1 class="mb-3 pl-20 text-xl font-bold text-gray-800 md:pl-0">Floraison</h1>

	<label for="preset" class="block text-xs text-gray-600">Preset</label>
	<div class="mt-1 flex gap-1">
		<button
			class={arrow}
			onclick={() => plant.step(-1)}
			aria-label="Previous"
			title="Previous preset (Left arrow key)">‹</button
		>
		<select
			id="preset"
			class="min-w-0 flex-1 rounded border border-gray-300 bg-white p-1.5 text-sm text-gray-900"
			value={plant.source}
			onchange={(e) => plant.load(e.currentTarget.value as PresetId)}
		>
			{#if plant.source === 'random'}
				<option value="random">Invented species</option>
			{/if}
			{#each presetGroups as [group, items] (group)}
				<optgroup label={group}>
					{#each items as { id, name } (id)}
						<option value={id}>{name}</option>
					{/each}
				</optgroup>
			{/each}
		</select>
		<button
			class={arrow}
			onclick={() => plant.step(1)}
			aria-label="Next"
			title="Next preset (Right arrow key)">›</button
		>
	</div>
	<p class="mt-1 h-4 text-xs text-gray-500">
		{#if plant.source !== 'random'}<i>{presets[plant.source].species}</i>{/if}
		{#if plant.modified}(modified){/if}
	</p>
	<div class="my-2 grid grid-cols-2 gap-2">
		<button class={button} onclick={() => plant.randomize()} title="Key: R">
			<span class="block font-semibold">Invent a species</span>
			<span class="block text-[11px] text-gray-500">All random</span>
		</button>
		<button class={button} onclick={() => plant.vary()} title="Key: V">
			<span class="block font-semibold">Grow a sibling</span>
			<span class="block text-[11px] text-gray-500">Same species</span>
		</button>
	</div>
	<div class="my-2 flex gap-2">
		<button class={button} onclick={() => plant.undo()} disabled={!plant.canUndo} title="Ctrl+Z"
			>Undo</button
		>
		<button class={button} onclick={() => plant.redo()} disabled={!plant.canRedo} title="Ctrl+Y"
			>Redo</button
		>
		<button
			class={button}
			onclick={() => plant.reset()}
			disabled={!plant.modified}
			title="Remove all changes since the preset was loaded">Reset</button
		>
	</div>

	{#if plant.params.inflorescence || flowers.length > 1}
		<div class="my-2 flex flex-wrap items-center gap-1 text-xs text-gray-600">
			<span
				title="Each model gets an equal part of the age range. With one model, buds are automatic."
			>
				Flower models by age:
			</span>
			{#each flowers.keys() as i (i)}
				<button
					class="rounded px-2 py-0.5 {i === model ? 'bg-rose-700 text-white' : 'bg-gray-200'}"
					onclick={() => (selected = i)}
				>
					{i + 1}
				</button>
			{/each}
			<button class="px-1 text-base" onclick={addModel} aria-label="Add a flower model">+</button>
			{#if flowers.length > 1}
				<button
					class="px-1 text-base"
					onclick={() => flowers.splice(Math.min(model, flowers.length - 1), 1)}
					aria-label="Remove this flower model">−</button
				>
			{/if}
			{#each rings.keys() as i (i)}
				{@const index = flowers.length + i}
				<button
					class="rounded px-2 py-0.5 {index === model ? 'bg-rose-700 text-white' : 'bg-gray-200'}"
					title="The flower of a ring"
					onclick={() => (selected = index)}
				>
					Ring{rings.length > 1 ? ` ${i + 1}` : ''}
				</button>
			{/each}
		</div>
	{/if}

	<Section title="Floral diagram" open>
		<FloralDiagram {flower} />
		<p class="text-center text-[11px] text-gray-500">Drag an organ to move its whorl</p>
		<Section title="Petal whorls">
			<WhorlList title="Petal" whorls={diagram.petal_whorls} shape={flower.petal} />
		</Section>
		<Section title="Sepal whorls">
			<WhorlList title="Sepal" whorls={diagram.sepal_whorls} shape={flower.sepal} />
		</Section>
		<Section title="Stamen whorls">
			<WhorlList title="Stamen" whorls={diagram.stamen_whorls} />
		</Section>
		<Section title="Pistil whorls">
			<WhorlList title="Pistil" whorls={diagram.pistil_whorls} />
		</Section>
		<Section title="Irregularity">
			<Fields target={diagram.jitter} fields={jitterFields} />
		</Section>
	</Section>
	<Section title="Petals" open>
		<Fields target={flower.petal} fields={petalFields} />
		<Fields target={flower} fields={budFields} />
	</Section>
	<Section
		title="Fused petals (tube)"
		enabled={flower.tube !== null}
		ontoggle={(on) => (flower.tube = on ? tube() : null)}
	>
		{#if flower.tube}
			<Fields target={flower.tube} fields={tubeFields} />
		{/if}
	</Section>
	<Section title="Sepals">
		<Fields target={flower.sepal} fields={petalFields} />
	</Section>
	<Section title="Stamens">
		<Fields target={flower.stamen} fields={stamenFields} />
	</Section>
	<Section title="Pistil">
		<Fields target={flower.pistil} fields={pistilFields} />
	</Section>
	<Section title="Receptacle">
		<Fields target={flower.receptacle} fields={receptacleFields} />
	</Section>
	<Section
		title="Inflorescence"
		open
		enabled={plant.params.inflorescence !== null}
		ontoggle={(on) => {
			plant.params.inflorescence = on ? inflorescence() : null;
			plant.revision += 1;
		}}
	>
		{#if plant.params.inflorescence}
			<InflorescenceEditor
				params={plant.params.inflorescence}
				flower={flowers[flowers.length - 1]}
			/>
		{/if}
	</Section>
	<Section
		title="Tree"
		open
		enabled={plant.params.tree !== null}
		ontoggle={(on) => {
			plant.params.tree = on ? tree() : null;
			plant.revision += 1;
		}}
	>
		{#if plant.params.tree}
			<TreeEditor params={plant.params.tree} />
		{/if}
	</Section>
</aside>
