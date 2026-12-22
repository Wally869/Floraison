<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title: string;
		open?: boolean;
		/** With `ontoggle`, the section has a checkbox that adds or removes it. */
		enabled?: boolean;
		ontoggle?: (enabled: boolean) => void;
		children: Snippet;
	}
	let { title, open = false, enabled = true, ontoggle, children }: Props = $props();
</script>

<details class="border-b border-gray-200 py-2" {open}>
	<summary class="cursor-pointer text-sm font-semibold text-gray-800 select-none">
		{title}
		{#if ontoggle}
			<input
				type="checkbox"
				class="float-right mt-1 accent-rose-700"
				aria-label="Enable {title}"
				checked={enabled}
				onchange={(e) => ontoggle(e.currentTarget.checked)}
			/>
		{/if}
	</summary>
	{#if enabled}
		<div class="pt-1 pl-1">{@render children()}</div>
	{/if}
</details>
