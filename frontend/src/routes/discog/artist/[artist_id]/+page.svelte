<script lang="ts">
import DiscogTable from "#lib/DiscogTable.svelte";
import type { PageProps } from "./$types";

const getKeyByValue = (obj: Object, value: string) => 
        Object.keys(obj).find(key => obj[key] === value);

let { data, params }: PageProps = $props();
const artists = $derived(data.releases[0].artists);
const artistName = artists.find(artist => artist.id.toString() === params.artist_id)?.name;
</script>

<h1>releases by {artistName}</h1>

<DiscogTable
	releases={data.releases}
	page="artist"
	currentId={Number(params.artist_id)}
/>
