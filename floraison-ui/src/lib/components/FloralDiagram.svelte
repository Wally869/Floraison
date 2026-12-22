<script lang="ts">
	/**
	 * Interactive floral diagram (paper section 4). The center is the top of the
	 * receptacle and the outer circle is its base. Drag an organ to move its
	 * whorl: outward for the radius, around for the angle.
	 */
	import type { FlowerParams, Whorl } from '$lib/params';
	import { rgbToHex } from '$lib/utils/colors';

	let { flower }: { flower: FlowerParams } = $props();

	const R = 80;
	const GOLDEN = Math.PI * (3 - Math.sqrt(5));
	/** An indefinite whorl can have hundreds of organs. This many show the area. */
	const MAX_DRAWN = 90;

	type Kind = 'sepal' | 'petal' | 'stamen' | 'pistil';
	const whorls = $derived.by(() => {
		const d = flower.diagram;
		const list = (kind: Kind, items: Whorl[]) => items.map((whorl) => ({ kind, whorl }));
		return [
			...list('sepal', d.sepal_whorls),
			...list('petal', d.petal_whorls),
			...list('stamen', d.stamen_whorls),
			...list('pistil', d.pistil_whorls)
		];
	});

	const fill = (kind: Kind, whorl: Whorl) =>
		rgbToHex(
			kind === 'stamen'
				? flower.stamen.anther_color
				: kind === 'pistil'
					? flower.pistil.color
					: (whorl.shape ?? flower[kind]).color
		);

	function organs(whorl: Whorl) {
		const count = whorl.indefinite ? 60 : Math.min(whorl.count, MAX_DRAWN);
		const step =
			whorl.pattern === 'EvenlySpaced'
				? (2 * Math.PI) / count
				: whorl.pattern === 'GoldenSpiral'
					? GOLDEN
					: whorl.pattern.CustomOffset;
		const inner = whorl.inner_radius ?? (whorl.indefinite ? 0 : whorl.radius);
		return Array.from({ length: count }, (_, i) => {
			const share = (i + 0.5) / count;
			const radius =
				inner === whorl.radius
					? whorl.radius
					: Math.sqrt(inner ** 2 + (whorl.radius ** 2 - inner ** 2) * share);
			return { radius: radius * R, angle: whorl.rotation_offset + step * i };
		});
	}

	/** Seen from above, angles go clockwise from the left. 90 degrees is the top. */
	const place = (angle: number, radius: number) =>
		`rotate(${(angle * 180) / Math.PI - 90}) translate(0 ${-radius})`;

	/** Crescent section of a petal-like organ. */
	function crescent(whorl: Whorl, radius: number) {
		const around = (2 * Math.PI * Math.max(radius, 8)) / Math.max(whorl.count, 1);
		const w = Math.min(Math.max(around * 0.46, 1.5), 22);
		return `M${-w} ${w * 0.3} Q0 ${-w * 0.75} ${w} ${w * 0.3} Q0 ${-w * 0.2} ${-w} ${w * 0.3}Z`;
	}

	let svg: SVGSVGElement;
	let drag: { whorl: Whorl; radius: number; angle: number } | null = null;

	function polar(event: PointerEvent) {
		const box = svg.getBoundingClientRect();
		const x = ((event.clientX - box.left) / box.width - 0.5) * 200;
		const y = ((event.clientY - box.top) / box.height - 0.5) * 200;
		return { radius: Math.hypot(x, y) / R, angle: Math.atan2(-y, -x) };
	}

	function start(event: PointerEvent, whorl: Whorl) {
		svg.setPointerCapture(event.pointerId);
		drag = { whorl, ...polar(event) };
	}

	function move(event: PointerEvent) {
		if (!drag) return;
		const { whorl } = drag;
		const now = polar(event);
		const shift = now.radius - drag.radius;
		const clamp = (r: number) => Math.min(Math.max(r, 0), 1);
		whorl.radius = clamp(whorl.radius + shift);
		if (whorl.inner_radius !== null) whorl.inner_radius = clamp(whorl.inner_radius + shift);
		const turn = whorl.rotation_offset + now.angle - drag.angle;
		whorl.rotation_offset = ((turn % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
		drag = { whorl, ...now };
	}
</script>

<svg
	bind:this={svg}
	viewBox="-100 -100 200 200"
	class="mx-auto block w-56 touch-none"
	role="img"
	aria-label="Floral diagram"
	onpointermove={move}
	onpointerup={() => (drag = null)}
	onpointercancel={() => (drag = null)}
>
	<circle r={R} fill="#f8faf5" stroke="#9ca3af" stroke-dasharray="3 3" />
	{#if flower.tube}
		<circle
			r={flower.tube.radius * R}
			fill="none"
			stroke={rgbToHex(flower.tube.color)}
			stroke-width="4"
		/>
	{/if}
	{#each whorls as { kind, whorl } (whorl)}
		<!-- The sliders of the whorl editor give the same function to the keyboard. -->
		<g
			class="cursor-grab"
			role="presentation"
			fill={fill(kind, whorl)}
			stroke="#374151"
			stroke-width="0.7"
			onpointerdown={(e) => start(e, whorl)}
		>
			{#each organs(whorl) as { radius, angle }, i (i)}
				<g transform={place(angle, radius)}>
					{#if kind === 'stamen'}
						<ellipse rx="2.6" ry="1.8" />
					{:else if kind === 'pistil'}
						<circle r={whorl.count > 8 || whorl.indefinite ? 2 : 5} />
					{:else}
						<path d={crescent(whorl, radius)} />
					{/if}
				</g>
			{/each}
		</g>
	{/each}
</svg>
