<script lang="ts">
import type { RecordWithArtists } from "#lib/bindings/RecordWithArtists.ts";
import { formatCatNo, formatCurrency } from "#lib/format.ts";

let expanded: Record<number, boolean> = $state({});

let {
	release,
	page,
	currentId,
}: {
	release: RecordWithArtists;
	page: "artist" | "label";
	currentId: number;
} = $props();

const primary = $derived(
	release.artists.find((a) => a.id === release.primary_artist_id),
);
const primaryArtistName = $derived(primary?.name ?? "Unknown artist");
const artistList = $derived(
	primary
		? [primary, ...release.artists.filter((a) => a !== primary)]
		: release.artists,
);
const medium = $derived(
	release.diameter_inches
		? `${release.diameter_inches}" ${release.medium.toLowerCase()}`
		: release.medium.toLowerCase(),
);
</script>

<tr>
	<td class="pr-4">
		{#if release.artists.length === 1}
			{#if page === "label"}
				<a href="/discog/artist/{release.artists[0].id}"
					>{release.artists[0].name}</a
				>
			{:else}
				{release.artists[0].name}
			{/if}
		{:else if expanded[release.id] ||
			(release.artists.length === 3 && expanded[release.id] == null)}
			<ul class="list-['/_'] list-outside pl-5 space-y-1">
				{#each artistList
					.sort((a, _) => a.id - release.primary_artist_id)
					.filter((a) => a.name != "Various") as artist}
					<li>
						{#if artist.id !== currentId}
							<a href="/discog/artist/{artist.id}">{artist.name}</a>
						{:else}
							{artist.name}
						{/if}
					</li>
				{/each}
			</ul>
			<div>
				<button
					type="button"
					class="cursor-pointer pl-5"
					onclick={() => (expanded[release.id] = false)}
				>
					^
				</button>
			</div>
		{:else}
			{primaryArtistName}
			<button
				type="button"
				class="cursor-pointer"
				onclick={() => (expanded[release.id] = true)}
			>
				...
			</button>
		{/if}
	</td>

	<td><i>{release.title}</i></td>
	<td>
		{#if page === "artist"}
			<a href="/discog/label/{release.label_id}">{release.label_name}</a>
		{:else}
			{release.label_name}
		{/if}
	</td>
	<td>{medium}</td>
	<td>{release.release_type.toLowerCase()}</td>
	<td>{formatCatNo(release.cat_no)}</td>
	<td>{release.released}</td>
	<td class="pl-4 text-right">{formatCurrency(release.value)}</td>
</tr>
