<script lang="ts">
import type { Release } from "#lib/types";
  let expanded = $state({});

let { release, page, currentId }: {
  release: Release;
  page: "artist" | "label";
  currentId: number;
} = $props();
</script>

<tr class="align-top border-b-1 border-gray-400 hover:bg-gray-100">
  <td class="pr-4">
    {#if release.artists.length === 1}
      {#if page === "label"}
        <a href="/discog/artist/{release.artists[0].id}">{
          release.artists[0].name
        }</a>
      {:else}
        {release.artists[0].name}
      {/if}
  {:else if (release.artists.length === 3 && expanded[release.id] == null) || expanded[release.id]}
  <ul class="list-['/_'] list-outside pl-5 space-y-1">
    {#each release.artists.filter(a => a.name != "Various") as artist}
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
    onclick={() => (expanded[release.id] = false)}>
    ^
      </div>
{:else}
    Various
  <button
    type="button"
    class="cursor-pointer "
    onclick={() => (expanded[release.id] = true)}
  >
   ...
  </button>
{/if}
</td>

  <td class="px-4"><i>{release.title}</i></td>
  <td class="px-4">
    {#if page === "artist"}
      <a href="/discog/label/{release.label_id}">{release.label_name}</a>
    {:else}
      {release.label_name}
    {/if}
  </td>
  <td class="px-3">{release.medium.replace(" inch vinyl", "\"")}</td>
  <td class="px-3">{release.release_type}</td>
  <td class="px-3">{release.cat_no.replace(" ", "").toLowerCase()}</td>
  <td class="px-3">{release.released}</td>
  <td class="pl-4">£{release.value.toFixed(2)}</td>
</tr>
