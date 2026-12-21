import type { SearchHit } from "../../../lib/types";

export interface HitGroup {
  id: string;
  title: string;
  hits: SearchHit[];
}

export function groupHits(hits: SearchHit[]): HitGroup[] {
  const byId = new Map<string, HitGroup>();
  for (const h of hits) {
    let g = byId.get(h.transcriptId);
    if (!g) {
      g = { id: h.transcriptId, title: h.title, hits: [] };
      byId.set(h.transcriptId, g);
    }
    g.hits.push(h);
  }
  return [...byId.values()];
}
