import type { SearchHit, Transcript, TranscriptSummary } from "../../types";
import { library } from "../state";
import { fail, norm, str, type Command } from "../util";

function words(t: Transcript): number {
  return t.segments.reduce((n, s) => n + s.text.split(/\s+/).filter(Boolean).length, 0);
}

export function summarize(t: Transcript): TranscriptSummary {
  const text = t.segments.map((s) => s.text).join(" ");
  return {
    id: t.id,
    sourcePath: t.sourcePath,
    title: t.title,
    durationMs: t.durationMs,
    modelId: t.modelId,
    language: t.language,
    createdAt: t.createdAt,
    wordCount: words(t),
    preview: text.length > 200 ? `${text.slice(0, 200).trimEnd()}…` : text,
  };
}

export function findTranscript(id: unknown): Transcript {
  const t = library.find((x) => x.id === id);
  if (!t) throw fail("notFound", str(id));
  return t;
}

const newestFirst = () => [...library].sort((a, b) => b.createdAt - a.createdAt);

function search(query: string, limit: number): SearchHit[] {
  const terms = norm(query).split(/\s+/).filter(Boolean);
  if (terms.length === 0) return [];
  const has = (s: string) => {
    const n = norm(s);
    return terms.every((t) => n.includes(t));
  };
  const hits: SearchHit[] = [];
  for (const t of newestFirst()) {
    const titleHit = has(t.title);
    t.segments.forEach((s, i) => {
      if ((titleHit && i === 0) || has(s.text)) {
        hits.push({ transcriptId: t.id, title: t.title, segmentIndex: i, startMs: s.startMs, text: s.text });
      }
    });
    if (hits.length >= limit) break;
  }
  return hits.slice(0, limit);
}

export const libraryCommands: Record<string, Command> = {
  list_transcripts: () => newestFirst().map(summarize),
  get_transcript: (a) => findTranscript(a.id),
  delete_transcript: (a) => {
    const i = library.findIndex((t) => t.id === a.id);
    if (i >= 0) library.splice(i, 1);
  },
  update_segment: (a) => {
    const t = findTranscript(a.id);
    const index = Number(a.index);
    if (!Number.isInteger(index) || index < 0 || index >= t.segments.length) throw fail("notFound", `segment ${str(a.index)}`);
    t.segments[index].text = str(a.text);
    t.edited = true;
    return t;
  },
  search: (a) => search(str(a.query), Number(a.limit) || 200),
};
