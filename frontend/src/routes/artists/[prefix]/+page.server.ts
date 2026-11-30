import { apiGet } from '#lib/server/api';
import { Artist } from '#lib/types';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
  const items = await apiGet<Artist[]>(`/artists/${encodeURIComponent(params.prefix)}`);
  return { prefix: params.prefix, items, itemType: 'artist' };
}
