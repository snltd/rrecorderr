<script lang="ts">
import type { RecordWithArtists } from "#lib/bindings/RecordWithArtists.ts";
import ArtistCell from "#lib/components/cells/ArtistCell.svelte";
import CatNoCell from "#lib/components/cells/CatNoCell.svelte";
import LabelCell from "#lib/components/cells/LabelCell.svelte";
import MediumCell from "#lib/components/cells/MediumCell.svelte";
import MoneyCell from "#lib/components/cells/MoneyCell.svelte";

let {
	release,
	page,
	currentId,
}: {
	release: RecordWithArtists;
	page: "artist" | "label";
	currentId: number;
} = $props();
</script>

<tr>
	<ArtistCell
		artists={release.artists}
		primaryId={release.primary_artist_id}
		{currentId}
		linkSingle={page === "label"}
	/>
	<td>
		<i><a href="/record/{release.id}">{release.title}</a></i>
	</td>
	<LabelCell
		id={release.label_id}
		name={release.label_name}
		link={page === "artist"}
	/>
	<MediumCell
		medium={release.medium}
		diameter={release.diameter_inches}
		colour={release.colour}
	/>
	<td>{release.release_type.toLowerCase()}</td>
	<CatNoCell value={release.cat_no} />
	<td>{release.released}</td>
	<MoneyCell value={release.value} class="pl-4" />
</tr>
