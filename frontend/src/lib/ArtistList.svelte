<script lang="ts">
import type { Artist } from "#lib/bindings/Artist.ts";

let {
	artists,
	currentId,
}: {
	artists: Artist[];
	currentId?: number;
} = $props();

const shown = $derived(artists.filter((a) => a.name !== "Various"));
</script>

{#each shown as artist (artist.id)}
	<li>
		{#if artist.id !== currentId}
			<a href="/discog/artist/{artist.id}">{artist.name}</a>
		{:else}
			{artist.name}
		{/if}
	</li>
{/each}
