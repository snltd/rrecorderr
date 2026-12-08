<script lang="ts">
let {
	id,
	name,
	link = true,
}: { id: number; name: string | null; link?: boolean } = $props();
</script>

<td>
	{#if link}
		<a href="/discog/label/{id}">{name}</a>
	{:else}
		{name}
	{/if}
</td>
