import type { Label } from "#lib/bindings/Label.ts";
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params }) => {
	const items = await apiGet<Label[]>(
		`/labels/${encodeURIComponent(params.prefix)}`,
	);
	return { prefix: params.prefix, items, itemType: "label" };
};
