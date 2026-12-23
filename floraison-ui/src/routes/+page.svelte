<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import PresetStepper from '$lib/components/PresetStepper.svelte';
	import ParameterPanel from '$lib/components/ParameterPanel.svelte';
	import ViewerControls from '$lib/components/ViewerControls.svelte';
	import { camera, plant, viewerSettings } from '$lib/state.svelte';
	import { download } from '$lib/utils/download';
	import { Viewer } from '$lib/three/viewer';
	import { Generator } from '$lib/workers/generator';

	let canvas: HTMLCanvasElement;
	let viewer: Viewer | undefined = $state.raw();
	let generator: Generator | undefined = $state.raw();
	let busy = $state(false);
	let error = $state('');
	let stats = $state('');
	let panelOpen = $state(false);
	let framedRevision = -1;

	onMount(() => {
		const view = new Viewer(canvas, (azimuth) => (camera.azimuth = azimuth));
		viewer = view;
		const worker = new Generator({
			onMesh(mesh, reframe, milliseconds) {
				error = '';
				const triangles = (mesh.indices.length / 3).toLocaleString('en');
				stats = `${triangles} triangles, ${milliseconds.toFixed(0)} ms`;
				view.setMesh(mesh, reframe);
			},
			onError: (message) => (error = message),
			onBusy: (value) => (busy = value)
		});
		generator = worker;
		return () => {
			worker.dispose();
			view.dispose();
		};
	});

	$effect(() => {
		const json = JSON.stringify(plant.params);
		untrack(() => plant.record(json));
		const reframe = plant.revision !== framedRevision;
		if (!generator) return;
		framedRevision = plant.revision;
		generator.request({ json, reframe });
	});

	$effect(() => viewer?.applySettings($state.snapshot(viewerSettings)));

	function onkeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') panelOpen = false;
		const target = e.target as HTMLElement;
		// These controls use the same keys.
		if (target.closest('input, select, textarea')) return;
		const command = e.ctrlKey || e.metaKey;
		const key = e.key.toLowerCase();
		if (command && key === 'z') {
			if (e.shiftKey) plant.redo();
			else plant.undo();
		} else if (command && key === 'y') plant.redo();
		else if (command || e.altKey) return;
		else if (key === 'arrowright') plant.step(1);
		else if (key === 'arrowleft') plant.step(-1);
		else if (key === 'r') plant.randomize();
		else if (key === 'v') plant.vary();
		else if (key === 'c') viewer?.frame();
		else return;
		e.preventDefault();
	}

	async function save(make: () => Promise<Blob> | undefined, extension: string) {
		try {
			const blob = await make();
			if (blob) download(blob, plant.source, extension);
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}
</script>

<svelte:head>
	<title>Floraison</title>
	<meta name="description" content="Procedural flowers from floral diagrams and inflorescences" />
</svelte:head>

<svelte:window {onkeydown} />

<main class="flex h-dvh w-screen overflow-hidden">
	<button
		class="fixed top-4 left-4 z-60 rounded-lg bg-white px-3 py-2 text-sm shadow md:hidden"
		onclick={() => (panelOpen = !panelOpen)}
		aria-expanded={panelOpen}
	>
		{panelOpen ? 'Close' : 'Edit'}
	</button>
	<ParameterPanel open={panelOpen} />
	<div class="relative min-w-0 flex-1 overflow-hidden">
		<canvas bind:this={canvas} class="absolute inset-0 block h-full w-full"></canvas>
		<ViewerControls
			onframe={() => viewer?.frame()}
			onscreenshot={() => save(() => viewer?.screenshot(), 'png')}
			onexport={() => save(() => viewer?.glb(), 'glb')}
		/>
		<PresetStepper />
		<p class="pointer-events-none absolute right-4 bottom-3 text-xs text-white/70" role="status">
			{busy ? 'Generating…' : stats}
		</p>
		{#if error}
			<p
				class="absolute bottom-4 left-1/2 -translate-x-1/2 rounded border border-red-300 bg-red-50 px-4 py-2 text-sm text-red-700"
				role="alert"
			>
				{error}
			</p>
		{/if}
	</div>
</main>
