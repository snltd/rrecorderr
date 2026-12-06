<script lang="ts">
import ArtistList from "#lib/ArtistList.svelte";
  import { formatDate, formatCatNo, formatCurrency } from "#lib/format.ts";
  	import { enhance } from "$app/forms";
import type { PageProps } from "./$types";
let { data,  } : PageProps = $props();
const rec = $derived(data.rec);
const dlClass = "grid grid-cols-[max-content_1fr] py-5 gap-x-6 gap-y-2 items-start [&>dt]:text-right [&>dt]:font-light";
</script>

<h1 class="text-center">
  {#if (rec.artists.length == 1)}
    <a href="/discog/artist/{rec.artists[0].id}">{rec.artists[0].name} </a>
  {:else}
    Various
  {/if}
  //
  <span class="italic">{rec.title}</span>
</h1>

<div class="flex flex-wrap justify-center items-start gap-12">
<dl class={dlClass}>
  <dt>label</dt>
  <dd><a href="/discog/label/{rec.label_id}">{rec.label_name}</a></dd>

  <dt>released</dt>
  <dd>{rec.released}</dd>
  
  <dt>cat no</dt>
  <dd>{formatCatNo(rec.cat_no)}</dd>

  <dt>is</dt>
  <dd>{rec.release_type}</dd>

  <dt>on</dt>
  <dd>{rec.medium}</dd>

  {#if (rec.colour != null)}
    <dt>colour</dt>
    <dd>{rec.colour}</dd>
  {/if}

  <dt>bought</dt>
  <dd>{formatDate(rec.created_at)}</dd>

  <dt>cost</dt>
  <dd>{formatCurrency(rec.cost)}</dd>

  {#if (rec.notes != null)}
    <dt>notes</dt>
    <dd>{rec.notes}</dd>
  {/if}

  {#if (rec.artists.length > 1)}
  <dt>artists</dt>
  <dd>
    <ul>
				<ArtistList artists={rec.artists} null />
      </ul>
    </dd>
  {/if}

  <dt>internal id</dt>
  <dd>{rec.id}</dd>
</dl>

<dl class={dlClass}>
  <dt>last scrape</dt>
  <dd>{formatDate(rec.discogs_updated)}</dd>
  <dt>vg+ estimate</dt>
  <dd>{formatCurrency(rec.discogs_vgplus_value)}</dd>

  <dt>cheapest UK</dt>
  <dd>{formatCurrency(rec.discogs_cheapest_uk)}</dd>

  <dt>cheapest world</dt>
  <dd>{formatCurrency(rec.discogs_cheapest_world)}</dd>
</dl>
</div>

<div class="flex items-center justify-center gap-4 py-6 text-gray-600">
<a href="https://discogs.com{rec.discogs_uri}">view on discogs</a>
//

  <a href="/edit/{rec.id}">edit</a>
//
<form
	method="POST"
	action="?/delete"
	use:enhance={({ cancel }) => {
		if (!confirm("Delete this record?")) cancel();
	}}
> <button type="submit">delete</button>
  </form>
	</div>
