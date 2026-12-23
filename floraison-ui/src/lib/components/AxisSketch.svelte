<script lang="ts">
	/**
	 * Draw the main axis as one 2D stroke (paper section 6.2), as seen from the
	 * camera. The size of the drawing has no effect, only its shape.
	 */
	type Point = [number, number];
	interface Props {
		stroke: Point[];
		/** After each new stroke. */
		ondraw: () => void;
	}
	let { stroke = $bindable(), ondraw }: Props = $props();

	const SIZE = 200;
	const MAX_POINTS = 40;
	let svg: SVGSVGElement;
	let drawing: Point[] | null = $state(null);

	// Points are stored with y up.
	const shown = $derived(drawing ?? stroke);
	const path = $derived(shown.map(([x, y]) => `${x},${SIZE - y}`).join(' '));

	function add(event: PointerEvent) {
		if (!drawing) return;
		const box = svg.getBoundingClientRect();
		const point: Point = [
			((event.clientX - box.left) / box.width) * SIZE,
			(1 - (event.clientY - box.top) / box.height) * SIZE
		];
		const last = drawing.at(-1);
		if (!last || Math.hypot(point[0] - last[0], point[1] - last[1]) > 3) drawing.push(point);
	}

	function finish() {
		if (drawing && drawing.length >= 4) {
			const points = $state.snapshot(drawing) as Point[];
			// A stroke that starts at the top was drawn backwards. One that goes
			// up and then down is a stem that hangs.
			const highest = Math.max(...points.map((p) => p[1]));
			const [start, end] = [points[0][1], points[points.length - 1][1]];
			if (start > end && highest - start < 0.15 * (highest - end)) points.reverse();
			const n = Math.min(points.length, MAX_POINTS);
			stroke = Array.from(
				{ length: n },
				(_, i) => points[Math.round((i * (points.length - 1)) / (n - 1))]
			);
			ondraw();
		}
		drawing = null;
	}
</script>

<div class="my-2">
	<div class="flex justify-between text-xs text-gray-600">
		<span>Axis sketch: draw the stem as you see it</span>
		{#if stroke.length}
			<button class="text-red-700 hover:underline" onclick={() => (stroke = [])}>Clear</button>
		{/if}
	</div>
	<svg
		bind:this={svg}
		viewBox="0 0 {SIZE} {SIZE}"
		class="mx-auto mt-1 block w-40 cursor-crosshair touch-none rounded border border-gray-300 bg-white"
		role="img"
		aria-label="Axis sketch"
		onpointerdown={(e) => {
			svg.setPointerCapture(e.pointerId);
			drawing = [];
			add(e);
		}}
		onpointermove={add}
		onpointerup={finish}
		onpointercancel={() => (drawing = null)}
	>
		<polyline points={path} fill="none" stroke="#4d7c0f" stroke-width="4" stroke-linecap="round" />
	</svg>
</div>
