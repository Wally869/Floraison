<script lang="ts">
	/** Editor for the whorls of one organ type. */
	import { petalFields } from '$lib/fields';
	import { whorl as newWhorl, type Arrangement, type PetalParams, type Whorl } from '$lib/params';
	import { copy } from '$lib/state.svelte';
	import Fields from './Fields.svelte';
	import Section from './Section.svelte';
	import Slider from './Slider.svelte';

	interface Props {
		title: string;
		whorls: Whorl[];
		/** The shared shape, if a whorl of this type can have its own one. */
		shape?: PetalParams;
	}
	let { title, whorls, shape }: Props = $props();

	const RAD = Math.PI / 180;
	const patternOf = (a: Arrangement) => (typeof a === 'string' ? a : 'CustomOffset');

	const isRegion = (w: Whorl) => w.indefinite || w.inner_radius !== null;
	function setRegion(w: Whorl, region: boolean) {
		w.inner_radius = region ? w.radius * 0.4 : null;
		w.inner_tilt = region ? w.tilt_angle * 0.3 : null;
		w.inner_scale = null;
		if (!region) w.indefinite = false;
	}
</script>

{#each whorls as whorl, index (whorl)}
	<div class="my-2 rounded border border-gray-200 bg-white p-2">
		<div class="flex items-center justify-between text-xs font-medium text-gray-700">
			<span>{title} whorl {index + 1}</span>
			<button class="text-red-700 hover:underline" onclick={() => whorls.splice(index, 1)}>
				Remove
			</button>
		</div>
		{#if !whorl.indefinite}
			<Slider label="Count" min={1} max={120} step={1} bind:value={whorl.count} />
		{/if}
		<Slider label="Radius" min={0} max={1} step={0.01} bind:value={whorl.radius} />
		<Slider
			label="Tilt"
			unit="°"
			min={0}
			max={170}
			step={1}
			bind:value={() => whorl.tilt_angle / RAD, (v) => (whorl.tilt_angle = v * RAD)}
		/>
		<Slider
			label="Rotation"
			unit="°"
			min={0}
			max={360}
			step={1}
			bind:value={() => whorl.rotation_offset / RAD, (v) => (whorl.rotation_offset = v * RAD)}
		/>
		<Slider label="Scale" min={0.1} max={2} step={0.01} bind:value={whorl.scale} />

		<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
			Arrangement
			<select
				class="rounded border border-gray-300 px-1 py-0.5"
				value={patternOf(whorl.pattern)}
				onchange={(e) => {
					const v = e.currentTarget.value;
					whorl.pattern = v === 'CustomOffset' ? { CustomOffset: 60 * RAD } : (v as 'EvenlySpaced');
				}}
			>
				<option value="EvenlySpaced">Evenly spaced</option>
				<option value="GoldenSpiral">Golden spiral</option>
				<option value="CustomOffset">Fixed step</option>
			</select>
		</label>
		{#if typeof whorl.pattern === 'object'}
			{@const step = whorl.pattern}
			<Slider
				label="Step"
				unit="°"
				min={-360}
				max={360}
				step={1}
				bind:value={() => step.CustomOffset / RAD, (v) => (step.CustomOffset = v * RAD)}
			/>
		{/if}

		<label class="my-1.5 flex items-center gap-2 text-xs text-gray-600">
			<input
				type="checkbox"
				class="accent-rose-700"
				checked={isRegion(whorl)}
				onchange={(e) => setRegion(whorl, e.currentTarget.checked)}
			/>
			Fill a region, not one circle
		</label>
		{#if isRegion(whorl)}
			<label class="my-1.5 flex items-center gap-2 text-xs text-gray-600">
				<input type="checkbox" class="accent-rose-700" bind:checked={whorl.indefinite} />
				Indefinite (∞): as many as fit
			</label>
			<Slider
				label="Inner radius"
				min={0}
				max={1}
				step={0.01}
				bind:value={() => whorl.inner_radius ?? 0, (v) => (whorl.inner_radius = v)}
			/>
			<Slider
				label="Inner tilt"
				unit="°"
				min={0}
				max={170}
				step={1}
				bind:value={
					() => (whorl.inner_tilt ?? whorl.tilt_angle) / RAD, (v) => (whorl.inner_tilt = v * RAD)
				}
			/>
			<Slider
				label="Inner scale"
				min={0.1}
				max={2}
				step={0.01}
				bind:value={() => whorl.inner_scale ?? whorl.scale, (v) => (whorl.inner_scale = v)}
			/>
		{/if}

		{#if shape}
			<Section
				title="Own shape"
				enabled={whorl.shape !== null}
				ontoggle={(on) => (whorl.shape = on ? copy(shape) : null)}
			>
				{#if whorl.shape}
					<Fields target={whorl.shape} fields={petalFields} />
				{/if}
			</Section>
		{/if}
	</div>
{/each}
<button
	class="my-1 w-full rounded border border-dashed border-gray-400 py-1 text-xs text-gray-600 hover:bg-gray-100"
	onclick={() => whorls.push(newWhorl({ tilt_angle: 1 }))}
>
	+ Add {title.toLowerCase()} whorl
</button>
