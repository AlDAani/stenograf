import type { TranscriptSummary } from "../../../lib/types";

export type Sort = "date" | "title";

export function sortTranscripts(items: TranscriptSummary[], sort: Sort, locale: string): TranscriptSummary[] {
  const list = [...items];
  if (sort === "title") list.sort((a, b) => a.title.localeCompare(b.title, locale, { numeric: true, sensitivity: "base" }));
  else list.sort((a, b) => b.createdAt - a.createdAt);
  return list;
}
