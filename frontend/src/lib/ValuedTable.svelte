<script lang="ts">
import type { ValuedRelease } from "#lib/types";
import ValuedRow from "#lib/ValuedRow.svelte";

let { releases }: ValuedRelease[] = $props();
</script>

<table class="data-table">
  <thead>
    <tr>
      <th>artist</th>
      <th>title</th>
      <th>label</th>
      <th>type</th>
      <th>catalogue</th>
      <th onclick={() => setSort("value_estimated")}>Estimated</th>
      <th>UK</th>
      <th>World</th>
    </tr>
  </thead>
  <tbody>
    {#each releases as release}
      <ValuedRow {release} />
    {/each}
  </tbody>
</table>
