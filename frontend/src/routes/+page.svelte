<script lang="ts">
import { resolve } from "$app/paths";
import type { PageProps } from "./$types";
import { formatDate } from "#lib/format.ts";

let { data }: PageProps = $props();
</script>

<div class="pt-30 items-center">
	<dl class="grid grid-cols-2 gap-x-6 gap-y-2">
		{#each data.count as medium}
			<dd class="text-right font-bold">{medium.medium}</dd>
			<dt>{medium.count}</dt>
		{/each}
	</dl>
</div>

<div class="pt-20 items-center">
	<dl class="grid grid-cols-2 gap-x-6 gap-y-2">
		<dd class="text-right font-bold">last record added</dd>
		<dt>{formatDate(data.lastUpdate.added)}</dt>
		<dd class="text-right font-bold">last Discogs scrape</dd>
		<dt>{formatDate(data.lastDiscogsUpdate.d_updated)}</dt>
	</dl>
</div>
