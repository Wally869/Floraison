<script lang="ts" generics="T extends object">
	/** Controls for a list of parameter fields. Edits `target` in place. */
	import type { Field } from '$lib/fields';
	import type { Color } from '$lib/params';
	import Slider from './Slider.svelte';
	import { hexToRgb, rgbToHex } from '$lib/utils/colors';

	let { target, fields }: { target: T; fields: Field<T>[] } = $props();

	const values = $derived(target as Record<string, number | Color | null>);
</script>

{#each fields as field (field.key)}
	{@const value = values[field.key]}
	{#if field.kind === 'range'}
		<div title={field.hint}>
			<Slider
				label={field.label}
				min={field.min}
				max={field.max}
				step={field.step}
				unit={field.unit}
				bind:value={() => value as number, (v) => (values[field.key] = v)}
			/>
		</div>
	{:else}
		<div class="my-1.5 flex items-center justify-between text-xs text-gray-600">
			<label class="flex items-center gap-2">
				{#if field.optional}
					<input
						type="checkbox"
						class="accent-rose-700"
						checked={value !== null}
						onchange={(e) => (values[field.key] = e.currentTarget.checked ? [1, 1, 1] : null)}
					/>
				{/if}
				{field.label}
			</label>
			{#if value !== null}
				<input
					type="color"
					class="h-6 w-10 cursor-pointer"
					aria-label={field.label}
					value={rgbToHex(value as Color)}
					oninput={(e) => (values[field.key] = hexToRgb(e.currentTarget.value))}
				/>
			{/if}
		</div>
	{/if}
{/each}
