<script lang="ts">
import "../app.css";
import AlphaLinks from "#lib/AlphaLinks.svelte";
import ValueLinks from "#lib/ValueLinks.svelte";

let { data, children } = $props();
const allInitials = new Set(data.artistInitials.concat(data.labelInitials));
</script>

<header class="flex items-start gap-4 border-b border-stone-300 px-4 py-3 bg-stone-50 sticky top-0">
  <a
    href="/"
    class="font-display text-6xl self-stretch flex items-center"
    aria-label="Home"
  ><svg
      viewBox="0 0 24 24"
      class="w-10 h-10"
      fill="none"
      stroke="currentColor"
      stroke-width="1.0"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M3 11 L12 3 L21 11" />
      <path d="M5 10 V21 H19 V10" />
      <path d="M10 21 V14 H14 V21" />
    </svg></a>
  <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
    <AlphaLinks
      label="artist"
      base="/artists"
      letters={data.artistInitials}
      allInitials={allInitials}
    />
    <AlphaLinks
      label="label"
      base="/labels"
      letters={data.labelInitials}
      allInitials={allInitials}
    />
    <ValueLinks label="valued" media={data.media} />
  </dl>
</header>

<main class="p-4">
  {@render children()}
</main>
