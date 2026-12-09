import type { FullMedium } from "#lib/bindings/FullMedium.ts";
import { apiGet } from "#lib/server/api.ts";

export async function load() {
	const [artistInitials, labelInitials, media] = await Promise.all([
		apiGet<string[]>("/initials/artists"),
		apiGet<string[]>("/initials/labels"),
		apiGet<FullMedium[]>("/value-combos"),
	]);
	return { artistInitials, labelInitials, media };
}
