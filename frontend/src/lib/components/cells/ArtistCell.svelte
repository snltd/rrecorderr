<script lang="ts">
import type { Artist } from "#lib/bindings/Artist.ts";
import ArtistList from "#lib/components/ArtistList.svelte";

let {
	artists,
	primaryId,
	currentId,
	linkSingle = false,
}: {
	artists: Artist[];
	primaryId?: number;
	currentId?: number;
	linkSingle?: boolean;
} = $props();

let expanded: boolean | null = $state(null);

const primary = $derived(artists.find((a) => a.id === primaryId));
const primaryName = $derived(primary?.name ?? "Unknown artist");
const isOpen = $derived(expanded ?? artists.length === 3);
</script>

<td class="pr-4">
	{#if artists.length === 1}
		{#if linkSingle}
			<a href="/discog/artist/{artists[0].id}">{artists[0].name}</a>
		{:else}
			{artists[0].name}
		{/if}
	{:else if isOpen}
		<ul class="list-['/_'] list-outside pl-5 space-y-1">
			<ArtistList {artists} {currentId} />
		</ul>
		<div>
			<button
				type="button"
				class="cursor-pointer pl-5"
				onclick={() => (expanded = false)}
			>
				^
			</button>
		</div>
	{:else}
		{primaryName}
		<button
			type="button"
			class="cursor-pointer"
			onclick={() => (expanded = true)}
		>
			...
		</button>
	{/if}
</td>
