<script lang="ts">
import "../app.css";
import AlphaLinks from "./AlphaLinks.svelte";
import ValueLinks from "./ValueLinks.svelte";

let { data, children } = $props();
const allInitials = $derived(
	new Set(data.artistInitials.concat(data.labelInitials)),
);
</script>

<header
	class="shadow-md sticky top-0 z-10 flex items-stretch gap-4 bg-stone-50/80 px-4 py-3 backdrop-blur-md"
>
	<div class="grid content-center border-r pr-4 gap-2">
		<a
			href="/"
			class="flex size-7 items-center justify-center border hover:bg-gray-300"
			aria-label="home"
			>/</a
		>
		<a
			href="/new"
			class="flex size-7 items-center justify-center border hover:bg-gray-300"
			aria-label="new"
			>+</a
		>
	</div>

	<dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
		<AlphaLinks
			label="artist"
			base="/artists"
			letters={data.artistInitials}
			allInitials={[...allInitials]}
		/>
		<AlphaLinks
			label="label"
			base="/labels"
			letters={data.labelInitials}
			allInitials={[...allInitials]}
		/>
		<ValueLinks label="valued" media={data.media} />
	</dl>
</header>

<main class="p-4">
	{@render children()}
</main>
