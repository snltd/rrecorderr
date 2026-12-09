import type { MediumCount } from "#lib/bindings/MediumCount.ts";
import type { PageServerLoad } from "./$types";
import { apiGet } from "#lib/server/api.ts";

export const load: PageServerLoad = async () => {
	const count: MediumCount[] = await apiGet("/front-page/count");
	const lastUpdate = await apiGet("/front-page/last-update");
	const lastDiscogsUpdate = await apiGet("/front-page/last-d-update");

	return {
		count,
		lastUpdate,
		lastDiscogsUpdate,
	};
};
