import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async () => {
	const prefixes: string[] = await apiGet("/initials/artists");
	return { prefixes };
};
