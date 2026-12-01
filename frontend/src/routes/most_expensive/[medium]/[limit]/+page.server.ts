import type { ValuedRecord } from "#lib/bindings/ValuedRecord.ts";
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params }) => {
	const releases: ValuedRecord[] = await apiGet<ValuedRecord[]>(
		`/most_expensive/${encodeURIComponent(params.medium)}/${encodeURIComponent(params.limit)}`,
	);
	return { releases };
};
