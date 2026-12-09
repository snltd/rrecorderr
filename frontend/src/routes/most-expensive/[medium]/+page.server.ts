import type { ValuedRecord } from "#lib/bindings/ValuedRecord.ts";
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params, url }) => {
	const query = new URLSearchParams({
		limit: "50",
	});

	const d = url.searchParams.get("d");
	if (d) query.set("diameter", d);

	const releases = await apiGet<ValuedRecord[]>(
		`/most-expensive/${params.medium}?${query}`,
	);
	return { releases };
};
