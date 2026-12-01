<script lang="ts">
import DiscogTable from "#lib/DiscogTable.svelte";
import type { PageProps } from "./$types";

let { data, params }: PageProps = $props();
</script>

<DiscogTable
	releases={data.releases}
	page="artist"
	currentId={Number(params.artist_id)}
/>
