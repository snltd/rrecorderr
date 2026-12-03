import type { OneRecord } from "#lib/bindings/OneRecord.ts";
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params }) => {
	const rec: OneRecord = await apiGet<OneRecord>(
		`/record/${encodeURIComponent(params.id)}`,
	);
	return { rec };
};
