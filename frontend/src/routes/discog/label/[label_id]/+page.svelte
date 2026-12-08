<script lang="ts">
import DiscogTable from "#lib/components/DiscogTable.svelte";
import type { PageProps } from "./$types";

let { data, params }: PageProps = $props();
const labelName = $derived(data.releases[0].label_name);
</script>

<h1>releases on {labelName}</h1>

<DiscogTable
	releases={data.releases}
	page="label"
	currentId={Number(params.label_id)}
/>
