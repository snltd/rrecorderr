<script lang="ts">
import type { PageProps } from "./$types";
import ValuedTable from "./ValuedTable.svelte";

let { data }: PageProps = $props();
</script>

<ValuedTable releases={data.releases} />
