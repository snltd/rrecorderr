<script lang="ts">
import DiscogRow from "#lib/DiscogRow.svelte";
import type { Release } from "#lib/types";

let { releases, page, currentId }: {
  releases: Release[];
  page: "artist" | "label";
  currentId: number;
} = $props();

let sortField = $state<keyof Release>("released");
let sortDir = $state<"asc" | "desc">("asc");

function setSort(field: keyof Release) {
  if (sortField === field) {
    sortDir = sortDir === "asc" ? "desc" : "asc";
  } else {
    sortField = field;
    sortDir = "asc";
  }
}

let sorted = $derived(
  [...releases].sort((a, b) => {
    const av = a[sortField] ?? "";
    const bv = b[sortField] ?? "";
    let cmp: number;

    if (typeof av === "number" && typeof bv === "number") {
      cmp = av - bv;
    } else {
      cmp = av > bv ? 1 : av < bv ? -1 : 0;
    }

    return sortDir === "asc" ? cmp : -cmp;
  }),
);
</script>

<table class="data-table">
  <thead>
    <tr class="border-b-2">
      <th onclick={() => setSort("artists")}>by</th>
      <th onclick={() => setSort("title")}>title</th>
      <th onclick={() => setSort("label_name")}>
        label
      </th>
      <th onclick={() => setSort("medium")}>on</th>
      <th onclick={() => setSort("release_type")}>is</th>
      <th onclick={() => setSort("cat_no")}>cat</th>
      <th onclick={() => setSort("released")}>year</th>
      <th onclick={() => setSort("value")}>value</th>
    </tr>
  </thead>
  <tbody>
    {#each sorted as release (release.id)}
      <DiscogRow {release} {page} {currentId} />
    {/each}
  </tbody>
</table>
