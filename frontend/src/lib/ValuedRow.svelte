<script lang="ts">
import { formatCatNo, formatCurrency } from "#lib/format.ts";
import type { ValuedRecord } from "./bindings/ValuedRecord";

let { release }: { release: ValuedRecord } = $props();
</script>

<tr>
	<td>
		{#if release.artists.length === 1}
			<a href="/discog/artist/{release.artists[0].id}">
				{release.artists[0].name}
			</a>
		{:else}
			Various
		{/if}
	</td>

	<td>
		<a href="https://discogs.com{release.discogs_uri}">{release.title}</a>
	</td>
	<td>
		<a href="/discog/label/{release.label_id}">{release.label_name}</a>
	</td>
	<td>{release.release_type}</td>
	<td class="px-3">{formatCatNo(release.cat_no)}</td>
	<td class="text-right">{formatCurrency(release.value_estimated)}</td>
	<td class="text-right">{formatCurrency(release.value_cheapest_uk)}</td>
	<td class="text-right">{formatCurrency(release.value_cheapest_world)}</td>
</tr>
