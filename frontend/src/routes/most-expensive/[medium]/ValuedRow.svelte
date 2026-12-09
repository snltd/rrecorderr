<script lang="ts">
import type { ValuedRecord } from "#lib/bindings/ValuedRecord.ts";
import ArtistCell from "#lib/components/cells/ArtistCell.svelte";
import CatNoCell from "#lib/components/cells/CatNoCell.svelte";
import LabelCell from "#lib/components/cells/LabelCell.svelte";
import MediumCell from "#lib/components/cells/MediumCell.svelte";
import MoneyCell from "#lib/components/cells/MoneyCell.svelte";

let { release }: { release: ValuedRecord } = $props();
</script>

<tr>
	<ArtistCell
		artists={release.artists}
		primaryId={release.primary_artist_id}
		currentId={0}
		linkSingle={true}
	/>
	<td>
		<i><a href="/record/{release.id}">{release.title}</a></i>
	</td>
	<LabelCell id={release.label_id} name={release.label_name} link={true} />
	<MediumCell medium={release.medium} diameter={release.diameter_inches} />
	<td>{release.release_type.toLowerCase()}</td>
	<CatNoCell value={release.cat_no} />
	<td>{release.released}</td>
	<MoneyCell value={release.d_value_estimate} class="pl-4" />
	<MoneyCell value={release.d_value_uk} class="pl-4" />
	<MoneyCell value={release.d_value_other} class="pl-4" />
</tr>
