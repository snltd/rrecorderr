<script lang="ts">
import type { ValuedRecord } from "#lib/bindings/ValuedRecord.ts";
import { Sorter } from "#lib/sorter.svelte.ts";
import ValuedRow from "./ValuedRow.svelte";

interface Props {
	releases: ValuedRecord[];
}

let { releases }: Props = $props();

const sorter = new Sorter(() => releases, "d_value_uk", "desc");
</script>

<table class="data-table">
	<thead>
		<tr>
			<th>artist</th>
			<th>title</th>
			<th>label</th>
			<th>medium</th>
			<th>type</th>
			<th>catalogue</th>
			<th>released</th>
			<th onclick={() => sorter.toggle("d_value_estimate")}>Estimated</th>
			<th onclick={() => sorter.toggle("d_value_uk")}>UK</th>
			<th onclick={() => sorter.toggle("d_value_other")}>World</th>
		</tr>
	</thead>
	<tbody>
		{#each sorter.sorted as release (release.id)}
			<ValuedRow {release} />
		{/each}
	</tbody>
</table>
