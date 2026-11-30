<script lang="ts">
let { data } = $props();

const currentLetter = data.prefix;

// console.log(data);
console.log(data.items);

const groups = $derived.by(() => {
  const map = new Map();
  for (const a of data.items) {
    const key = (a.name[1] ?? "").toUpperCase() || "·";
    if (!map.has(key)) map.set(key, []);
    map.get(key).push(a);
  }
  return [...map].sort(([a], [b]) => a.localeCompare(b));
});
</script>

<svelte:head>
  <title>{data.itemType}: {data.prefix}</title>
</svelte:head>

<div class="columns-[16rem] gap-x-10">
  {#each groups as [letter, list] (letter)}
    <section class="mb-6 break-inside-avoid">
      <h2 class="mb-1 border-b border-gray-400 font-semibold tracking-wide text-gray-500">
        {currentLetter.toUpperCase()}{letter.toLowerCase()}
      </h2>
      <ul class="list-none">
        {#each list as item (item.id)}
          <li class="relative pl-4 py-0.5">
            <span class="absolute left-0">/</span>
            <a href="/discog/{data.itemType}/{item.id}">{item.name}</a>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>
