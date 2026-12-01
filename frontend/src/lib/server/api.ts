import { error } from "@sveltejs/kit";

export async function apiGet<T>(path: string): Promise<T> {
	const base = process.env.API_URL ?? "http://localhost:3456";
	const response = await fetch(`${base}${path}`);
	if (!response.ok) {
		error(response.status, `API returned ${response.status} for ${path}`);
	}
	return response.json() as Promise<T>;
}
