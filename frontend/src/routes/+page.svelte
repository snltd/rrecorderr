<script lang="ts">
import { resolve } from "$app/paths";
import type { PageProps } from "./$types";

let { data }: PageProps = $props();
</script>

<ul>
	{#each data.prefixes as prefix (prefix)}
		<li>
			<a href={resolve("/artists/[prefix]", { prefix })}>{prefix}</a>
		</li>
	{/each}
</ul>
