<script lang="ts">
	/** Name of the plant, with arrows to the previous and the next preset. */
	import { presets, type Preset } from '$lib/presets';
	import { plant } from '$lib/state.svelte';

	const preset: Preset | null = $derived(plant.source === 'random' ? null : presets[plant.source]);
	const button = 'px-4 py-2 text-xl leading-none text-gray-700 hover:bg-gray-100';
</script>

<div
	class="absolute bottom-10 left-1/2 z-10 flex -translate-x-1/2 items-stretch overflow-hidden rounded-full border border-black/10 bg-white/95 shadow md:bottom-6"
>
	<button
		class={button}
		onclick={() => plant.step(-1)}
		aria-label="Previous preset"
		title="Previous preset (Left arrow key)">‹</button
	>
	<div class="w-44 self-center text-center leading-tight">
		<div class="truncate text-sm font-semibold text-gray-800">
			{preset?.name ?? 'Invented species'}
		</div>
		<div class="truncate text-[11px] text-gray-500 italic">
			{preset?.species ?? 'Planta fortuita'}
		</div>
	</div>
	<button
		class={button}
		onclick={() => plant.step(1)}
		aria-label="Next preset"
		title="Next preset (Right arrow key)">›</button
	>
</div>
