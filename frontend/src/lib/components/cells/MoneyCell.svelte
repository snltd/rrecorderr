<script lang="ts">
import { formatCurrency } from "#lib/format.ts";

let { value, class: cls = "" }: { value: number | null; class?: string } =
	$props();
</script>

<td class="text-right {cls}">{formatCurrency(value)}</td>
