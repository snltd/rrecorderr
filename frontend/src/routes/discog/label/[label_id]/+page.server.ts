import { apiGet } from '#lib/server/api.ts';
import type { RecordWithArtists } from '#lib/bindings/RecordWithArtists.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
  const releases = await apiGet<RecordWithArtists[]>(
    `/discog/label/${encodeURIComponent(params.label_id)}`,
  );
  return { releases };
}
