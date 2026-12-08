<script lang="ts">
let { medium, diameter, colour, class: cls = "" } = $props();

const value = $derived.by(() => {
	const base = diameter ? `${diameter}" ${medium}` : medium;
	return colour ? `⊙ ${base}` : base;
});
</script>

<td title={colour ? colour : undefined} class="text-right {cls}">{value}</td>
