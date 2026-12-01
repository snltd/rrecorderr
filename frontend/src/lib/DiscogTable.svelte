<script lang="ts">
import type { RecordWithArtists } from "#lib/bindings/RecordWithArtists.ts";
import DiscogRow from "#lib/DiscogRow.svelte";
import { Sorter } from "#lib/sorter.svelte.ts";

let { releases, page, currentId }: {
  releases: RecordWithArtists[];
  page: "artist" | "label";
  currentId: number;
} = $props();

const sorter = new Sorter(() => releases, "released");
</script>

<table class="data-table">
  <thead>
    <tr>
      <th onclick={() => sorter.toggle("artists")}>by</th>
      <th onclick={() => sorter.toggle("title")}>title</th>
      <th onclick={() => sorter.toggle("label_name")}>
        label
      </th>
      <th onclick={() => sorter.toggle("medium")}>on</th>
      <th onclick={() => sorter.toggle("release_type")}>is</th>
      <th onclick={() => sorter.toggle("cat_no")}>cat</th>
      <th onclick={() => sorter.toggle("released")}>year</th>
      <th class="text-right" onclick={() => sorter.toggle("value")}>value</th>
    </tr>
  </thead>
  <tbody>
    {#each sorter.sorted as release (release.id)}
      <DiscogRow {release} {page} {currentId} />
    {/each}
  </tbody>
</table>
