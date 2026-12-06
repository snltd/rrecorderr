import type { OneRecord } from "#lib/bindings/OneRecord.ts";
import { error, fail, redirect } from '@sveltejs/kit';
import { apiGet } from "#lib/server/api.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async ({ params }) => {
	const rec: OneRecord = await apiGet<OneRecord>(
		`/record/${encodeURIComponent(params.id)}`,
	);

  if (!rec) error(404, 'Record not found');

  return { rec};
}

export const actions = {
  default: async ({ params, request }) => {
    const formData = await request.formData();
    const title = formData.get('title')?.toString().trim();
    const artist = formData.get('artist')?.toString().trim();
    const discogs_uri = formData.get('discogs_uri')?.toString().trim();

    if (!title || !artist) {
      return fail(400, {
        error: 'Title and artist are required.',
        data: { title, artist, discogs_uri }
      });
    }

    // Update DB using params.id...
    // await db.updateRecord(params.id, { title, artist, discogs_uri });

    redirect(303, '/');
  }
};
