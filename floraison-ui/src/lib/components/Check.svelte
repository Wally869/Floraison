<script lang="ts">
	/** A checkbox with its label. */
	let { label, checked = $bindable() }: { label: string; checked: boolean } = $props();
</script>

<label class="my-1.5 flex items-center gap-2 text-xs text-gray-600">
	<input type="checkbox" class="accent-rose-700" bind:checked />
	{label}
</label>
