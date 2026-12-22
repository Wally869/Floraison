<script lang="ts">
	/** One bound value. For a list of parameters, use `Fields`. */
	interface Props {
		label: string;
		value: number;
		min: number;
		max: number;
		step: number;
		unit?: string;
	}
	let { label, value = $bindable(), min, max, step, unit = '' }: Props = $props();
	const digits = $derived(step >= 1 ? 0 : step >= 0.1 ? 1 : step >= 0.01 ? 2 : 3);
</script>

<label class="my-1.5 block">
	<span class="flex justify-between text-xs text-gray-600">
		<span>{label}</span>
		<span class="tabular-nums">{value.toFixed(digits)}{unit}</span>
	</span>
	<!-- The limits grow, so that a preset value outside them does not change. -->
	<input
		type="range"
		class="block w-full accent-rose-700"
		min={Math.min(min, value)}
		max={Math.max(max, value)}
		{step}
		{value}
		oninput={(e) => (value = e.currentTarget.valueAsNumber)}
	/>
</label>
