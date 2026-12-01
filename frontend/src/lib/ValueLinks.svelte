<script lang="ts">
let { label, media } = $props();
</script>

<dt class="">{label}</dt>
<dd class="flex flex-wrap items-start gap-x-1">
  {#each media as medium}
    <a
      href="/most_expensive/{encodeURIComponent(medium)}/50"
      class="flex px-1 items-center justify-center border-1 hover:bg-gray-300"
    >{medium.replace(" inch vinyl", "\"").replace(" inch cd", "\" CD")}</a>
  {/each}
</dd>
