import type { Artist } from "#lib/bindings/Artist.ts";
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params }) => {
	const items = await apiGet<Artist[]>(
		`/artists/${encodeURIComponent(params.prefix)}`,
	);
	return { prefix: params.prefix, items, itemType: "artist" };
};
