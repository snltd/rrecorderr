<script lang="ts">
import { formatCatNo } from "#lib/format.ts";

let { value, class: cls = "" }: { value: string | null; class?: string } =
	$props();
</script>

<td class="text-right {cls}">{formatCatNo(value)}</td>
