<script lang="ts">
	/** The sky from above. Drag the sun: the center is overhead, the edge is low. */
	import { MIN_SUN_HEIGHT, type SunPlace } from '$lib/state.svelte';
	import Slider from './Slider.svelte';

	let { sun }: { sun: SunPlace } = $props();

	const R = 42;
	const range = 90 - MIN_SUN_HEIGHT;
	const radians = $derived((sun.angle * Math.PI) / 180);
	const far = $derived((R * (90 - sun.height)) / range);
	const x = $derived(far * Math.sin(radians));
	const y = $derived(far * Math.cos(radians));

	function drag(e: PointerEvent & { currentTarget: SVGElement }) {
		if (e.type === 'pointerdown') e.currentTarget.setPointerCapture(e.pointerId);
		else if (!e.buttons) return;
		const r = e.currentTarget.getBoundingClientRect();
		const [px, py] = [
			((e.clientX - r.left) / r.width - 0.5) * 100,
			((e.clientY - r.top) / r.height - 0.5) * 100
		];
		const distance = Math.min(Math.hypot(px, py) / R, 1);
		sun.height = Math.round(90 - distance * range);
		sun.angle = (Math.round((Math.atan2(px, py) * 180) / Math.PI) + 360) % 360;
	}
</script>

<div class="my-2 flex flex-col items-center">
	<svg
		viewBox="-50 -50 100 100"
		class="h-28 w-28 cursor-grab touch-none active:cursor-grabbing"
		role="img"
		aria-label="Position of the sun, seen from above"
		onpointerdown={drag}
		onpointermove={drag}
	>
		<circle r={R} class="fill-sky-100 stroke-sky-300" />
		<circle r={R / 2} class="fill-none stroke-sky-300" stroke-dasharray="2 3" />
		<!-- The plant -->
		<circle r="3" class="fill-green-600" />
		<line x2={x} y2={y} class="stroke-amber-400" stroke-dasharray="3 2" />
		<circle cx={x} cy={y} r="6" class="fill-amber-400 stroke-amber-600" />
		<text y="49" text-anchor="middle" font-size="7" class="fill-gray-500">front</text>
	</svg>
</div>
<Slider label="Sun direction" min={0} max={359} step={1} unit="°" bind:value={sun.angle} />
<Slider
	label="Sun height"
	min={MIN_SUN_HEIGHT}
	max={90}
	step={1}
	unit="°"
	bind:value={sun.height}
/>
