<script lang="ts">
type Medium = { medium: string; diameter_inches?: number | null };

let { label, media }: { label: string; media: Medium[] } = $props();
const links = $derived(
	media.map(({ medium, diameter_inches: d }) => {
		const path = `/most-expensive/${encodeURIComponent(medium)}`;
		const size = d ? `${d}"` : "";
		const mediumPrint = medium == "vinyl" ? "" : medium;

		return {
			href: d ? `${path}?d=${d}` : path,
			text: `${size}${mediumPrint}` || mediumPrint,
		};
	}),
);
</script>

<dt>{label}</dt>
<dd class="flex flex-wrap items-start gap-x-1">
	{#each links as { href, text } (href)}
		<a
			{href}
			class="flex px-1 items-center justify-center border hover:bg-gray-300"
			>{text}</a
		>
	{/each}
</dd>
