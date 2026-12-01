<script lang="ts">
import type { ValuedRecord } from "#lib/bindings/ValuedRecord.ts";
import { Sorter } from "#lib/sorter.svelte.ts";
import ValuedRow from "#lib/ValuedRow.svelte";

interface Props {
	releases: ValuedRecord[];
}

let { releases }: Props = $props();

const sorter = new Sorter(() => releases, "value_cheapest_uk", "desc");
</script>

<table class="data-table">
	<thead>
		<tr>
			<th>artist</th>
			<th>title</th>
			<th>label</th>
			<th>type</th>
			<th>catalogue</th>
			<th onclick={() => sorter.toggle("value_estimated")}>Estimated</th>
			<th onclick={() => sorter.toggle("value_cheapest_uk")}>UK</th>
			<th onclick={() => sorter.toggle("value_cheapest_world")}>World</th>
		</tr>
	</thead>
	<tbody>
		{#each sorter.sorted as release (release.id)}
			<ValuedRow {release} />
		{/each}
	</tbody>
</table>
