import { apiGet } from '#lib/server/api';
import { Label } from '#lib/types';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
  const items = await apiGet<Label[]>(`/labels/${encodeURIComponent(params.prefix)}`);
  return { prefix: params.prefix, items, itemType: 'label' };
}
