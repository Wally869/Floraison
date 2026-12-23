<script lang="ts" generics="T extends string">
	/** A list of names to choose one from. */
	interface Props {
		label: string;
		value: T;
		/** Name of each value. */
		names: Record<T, string>;
	}
	let { label, value = $bindable(), names }: Props = $props();
	const items = $derived(Object.entries(names) as [T, string][]);
</script>

<label class="my-1.5 flex items-center justify-between text-xs text-gray-600">
	{label}
	<select class="rounded border border-gray-300 px-1 py-0.5" bind:value>
		{#each items as [id, name] (id)}
			<option value={id}>{name}</option>
		{/each}
	</select>
</label>
