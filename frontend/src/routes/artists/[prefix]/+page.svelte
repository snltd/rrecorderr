<script lang="ts">
import ArtistsOrLabels from "#lib/components/ArtistsOrLabels.svelte";

let { data } = $props();
</script>

<ArtistsOrLabels {data} />
