<script lang="ts">
let { label, base, letters, allInitials }: {
  label: string;
  base: string;
  letters: string[];
  allInitials: string[];
} = $props();
</script>

<dt class="">{label}</dt>
<dd class="flex flex-wrap items-start gap-x-1 uppercase">
  {#each allInitials as initial}
    {#if letters.includes(initial)}
      <a
        href="{base}/{encodeURIComponent(initial)}"
        class="flex size-5 items-center justify-center border-1 hover:bg-gray-300"
      >{initial}</a>
    {:else}
      <span
        class="flex size-5 items-center justify-center border-1 border-gray-400"
      >
        &nbsp;
      </span>
    {/if}
  {/each}
</dd>
