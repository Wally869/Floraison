<script lang="ts">
	import { branchFields, crownNames, petalFields, treeFields, treeLeafFields } from '$lib/fields';
	import type { TreeParams } from '$lib/params';
	import Choice from './Choice.svelte';
	import Fields from './Fields.svelte';
	import Section from './Section.svelte';

	let { params }: { params: TreeParams } = $props();
</script>

<p class="my-1 text-[11px] text-gray-500">
	Branches carry the flower. With an inflorescence, they carry the inflorescence.
</p>
<Choice label="Crown" names={crownNames} bind:value={params.crown} />
<Fields target={params} fields={treeFields} />
<Section title="Branches">
	<Fields target={params} fields={branchFields} />
</Section>
<Section title="Tree leaves">
	<Fields target={params} fields={treeLeafFields} />
	<Fields target={params.leaf} fields={petalFields} />
</Section>
