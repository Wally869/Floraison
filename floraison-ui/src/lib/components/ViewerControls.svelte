<script lang="ts">
	import { viewerSettings as settings } from '$lib/state.svelte';
	import ColorPicker from './ColorPicker.svelte';
	import SunPad from './SunPad.svelte';
	import Slider from './Slider.svelte';

	interface Props {
		onframe: () => void;
		onscreenshot: () => void;
		onexport: () => void;
	}
	let { onframe, onscreenshot, onexport }: Props = $props();
	let open = $state(false);

	const button =
		'rounded-lg border border-black/10 bg-white/95 px-3 py-2 text-sm text-gray-800 shadow hover:bg-white';
	const styles = [
		['stylized', 'Stylized', 'Clear colors and simple light'],
		['realistic', 'Realistic', 'Garden light, light through the petals, veins and bark']
	] as const;
	const toggles = [
		['shadows', 'Shadows'],
		['wireframe', 'Wireframe'],
		['showAxes', 'Axes']
	] as const;
	const colors = [
		['backgroundColor', 'Background'],
		['skyColor', 'Sky light'],
		['groundColor', 'Ground light'],
		['directionalColor', 'Sun light']
	] as const;
</script>

<div class="absolute top-4 right-4 z-20 flex flex-col items-end gap-2">
	<div class="flex flex-wrap justify-end gap-2">
		<div
			class="order-last flex overflow-hidden rounded-lg border border-black/10 bg-white/95 text-sm shadow sm:order-first"
			role="group"
			aria-label="Rendering style"
		>
			{#each styles as [id, label, title] (id)}
				<button
					class="px-3 py-2 {settings.style === id
						? 'bg-rose-700 text-white'
						: 'text-gray-800 hover:bg-white'}"
					aria-pressed={settings.style === id}
					{title}
					onclick={() => (settings.style = id)}>{label}</button
				>
			{/each}
		</div>
		<button class={button} onclick={onframe} title="Default view of the complete plant (key: C)"
			>Center</button
		>
		<button class={button} onclick={onscreenshot} title="Square PNG, 2048 pixels">PNG</button>
		<button class={button} onclick={onexport} title="3D model, binary glTF">GLB</button>
		<button class={button} onclick={() => (open = !open)} aria-expanded={open}>View</button>
	</div>
	{#if open}
		<div
			class="max-h-[calc(100dvh-10rem)] w-64 overflow-y-auto rounded-lg border border-black/10 bg-white/95 p-4 text-xs text-gray-600 shadow"
		>
			{#each toggles as [key, label] (key)}
				<label class="my-1.5 flex items-center gap-2">
					<input type="checkbox" class="accent-rose-700" bind:checked={settings[key]} />
					{label}
				</label>
			{/each}
			{#if settings.style === 'realistic'}
				<label class="my-1.5 flex items-center gap-2">
					<input type="checkbox" class="accent-rose-700" bind:checked={settings.garden} />
					Garden background
				</label>
				<Slider label="Depth blur" min={0} max={1} step={0.05} bind:value={settings.depthBlur} />
			{/if}
			{#each colors as [key, label] (key)}
				<div class="my-1.5 flex items-center justify-between">
					{label}
					<ColorPicker {label} bind:value={settings[key]} />
				</div>
			{/each}
			<SunPad sun={settings.sun[settings.style]} />
			<Slider label="Exposure" min={0.3} max={2} step={0.05} bind:value={settings.exposure} />
			<Slider
				label="Ambient light"
				min={0}
				max={4}
				step={0.05}
				bind:value={settings.ambientIntensity}
			/>
			<Slider
				label="Sun strength"
				min={0}
				max={6}
				step={0.05}
				bind:value={settings.directionalIntensity}
			/>
		</div>
	{/if}
</div>
