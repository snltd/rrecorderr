import type { RecordWithArtists } from './bindings/RecordWithArtists';

export interface PageProps {
  artistInitials: string[];
  labelInitials: string[];
  artists: string[];
  labels: string[];
  media: string[];
  prefix: string;
  releases: RecordWithArtists;
}
