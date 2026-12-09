<script lang="ts">
import DiscogTable from "#lib/components/DiscogTable.svelte";
import type { PageProps } from "./$types";

let { data, params }: PageProps = $props();
const artists = $derived(data.releases[0].artists);
const artistName = $derived(
	artists.find((artist) => artist.id.toString() === params.artist_id)?.name,
);
</script>

<h1>releases by {artistName}</h1>

<DiscogTable
	releases={data.releases}
	page="artist"
	currentId={Number(params.artist_id)}
/>
