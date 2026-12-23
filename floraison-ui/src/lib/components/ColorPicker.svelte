<script lang="ts">
	/**
	 * Color box with its own picker. A click on the box opens and closes it. The
	 * browser closes a popover after a click anywhere else, or after Escape.
	 */
	import { hexToRgb, hsvToRgb, rgbToHex, rgbToHsv } from '$lib/utils/colors';

	interface Props {
		label: string;
		/** `#rrggbb` */
		value: string;
	}
	let { label, value = $bindable() }: Props = $props();

	const id = $props.id();
	const [WIDTH, HEIGHT, GAP] = [208, 232, 6];
	let box: HTMLButtonElement;
	let popover: HTMLDivElement;
	let open = $state(false);
	let place = $state({ left: 0, top: 0 });
	/** Kept apart from `value`: gray has no hue, and black has no saturation. */
	let hsv: [number, number, number] = $state([0, 0, 0]);

	function follow(hex: string) {
		if (rgbToHex(hsvToRgb(...hsv)) !== hex) hsv = rgbToHsv(hexToRgb(hex));
	}

	function set(next: [number, number, number]) {
		hsv = next;
		value = rgbToHex(hsvToRgb(...next));
	}

	function beforeToggle(e: ToggleEvent) {
		if (e.newState !== 'open') return;
		follow(value.toLowerCase());
		const r = box.getBoundingClientRect();
		// Beside the box, so that the boxes above and below it stay free.
		const left = r.left - GAP - WIDTH;
		place = {
			left: left >= GAP ? left : Math.min(r.right + GAP, window.innerWidth - WIDTH - GAP),
			top: Math.max(GAP, Math.min(r.top, window.innerHeight - HEIGHT - GAP))
		};
	}

	const clamp = (x: number) => Math.min(Math.max(x, 0), 1);

	function pick(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (e.type === 'pointerdown') e.currentTarget.setPointerCapture(e.pointerId);
		else if (!e.buttons) return;
		const r = e.currentTarget.getBoundingClientRect();
		set([hsv[0], clamp((e.clientX - r.left) / r.width), 1 - clamp((e.clientY - r.top) / r.height)]);
	}

	function nudge(e: KeyboardEvent) {
		const step = {
			ArrowLeft: [-0.02, 0],
			ArrowRight: [0.02, 0],
			ArrowUp: [0, 0.02],
			ArrowDown: [0, -0.02]
		}[e.key];
		if (!step) return;
		// The arrow keys also change the preset.
		e.preventDefault();
		e.stopPropagation();
		set([hsv[0], clamp(hsv[1] + step[0]), clamp(hsv[2] + step[1])]);
	}

	function type(e: Event & { currentTarget: HTMLInputElement }) {
		const text = e.currentTarget.value.trim().replace(/^#?/, '#').toLowerCase();
		if (/^#[0-9a-f]{6}$/.test(text)) {
			follow(text);
			value = text;
		}
		e.currentTarget.value = value;
	}
</script>

<!-- The panel below the box can scroll away from under the picker. -->
<svelte:window
	onscrollcapture={() => open && popover.hidePopover()}
	onresize={() => open && popover.hidePopover()}
/>

<button
	bind:this={box}
	type="button"
	class="h-6 w-10 cursor-pointer rounded border border-black/25"
	style:background-color={value}
	popovertarget={id}
	aria-label={label}
	title={value}
></button>
<div
	bind:this={popover}
	{id}
	popover="auto"
	role="dialog"
	aria-label={label}
	class="fixed m-0 rounded-lg border border-black/15 bg-white p-3 text-xs text-gray-700 shadow-lg"
	style:inset="auto"
	style:width="{WIDTH}px"
	style:left="{place.left}px"
	style:top="{place.top}px"
	onbeforetoggle={beforeToggle}
	ontoggle={(e) => (open = e.newState === 'open')}
>
	<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
	<div
		class="relative h-32 cursor-crosshair touch-none rounded"
		style:background="linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff,
		hsl({hsv[0] * 360} 100% 50%))"
		role="application"
		tabindex="0"
		aria-label="Saturation and brightness"
		onpointerdown={pick}
		onpointermove={pick}
		onkeydown={nudge}
	>
		<span
			class="pointer-events-none absolute h-3 w-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white shadow-[0_0_0_1px_rgba(0,0,0,0.5)]"
			style:left="{hsv[1] * 100}%"
			style:top="{(1 - hsv[2]) * 100}%"
		></span>
	</div>
	<input
		type="range"
		class="hue my-3 block h-3 w-full cursor-pointer appearance-none rounded"
		aria-label="Hue"
		min="0"
		max="360"
		value={hsv[0] * 360}
		oninput={(e) => set([e.currentTarget.valueAsNumber / 360, hsv[1], hsv[2]])}
	/>
	<label class="flex items-center justify-between">
		Hex
		<input
			class="w-24 rounded border border-gray-300 px-1.5 py-0.5 font-mono"
			{value}
			maxlength="7"
			spellcheck="false"
			onchange={type}
		/>
	</label>
</div>

<style>
	.hue {
		background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00);
	}
</style>
