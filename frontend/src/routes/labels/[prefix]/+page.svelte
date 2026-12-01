<script lang="ts">
import BigList from "#lib/BigList.svelte";
let { data } = $props();
</script>

<BigList data={data} />
