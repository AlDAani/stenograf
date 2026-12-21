import { dirName } from "../../format";
import type { ExportFormat, ExportOptions, Transcript } from "../../types";
import { MODELS } from "../data/models";
import { settings } from "../state";
import { delay, fail, stem, type Command } from "../util";
import { findTranscript } from "./library";

interface Paragraph {
  startMs: number;
  text: string;
}

function clock(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const pad = (n: number) => String(n).padStart(2, "0");
  const tail = `${pad(Math.floor((total % 3600) / 60))}:${pad(total % 60)}`;
  return h > 0 ? `${h}:${tail}` : tail;
}

function cueTime(ms: number, sep: "," | "."): string {
  const pad = (n: number, w = 2) => String(n).padStart(w, "0");
  const h = Math.floor(ms / 3_600_000);
  const m = Math.floor((ms % 3_600_000) / 60_000);
  const s = Math.floor((ms % 60_000) / 1000);
  return `${pad(h)}:${pad(m)}:${pad(s)}${sep}${pad(ms % 1000, 3)}`;
}

const FILLERS = /(^|[\s,])(?:ну|вот|э+|эм+|типа|как бы|uh|um)(?=[\s,.!?…]|$)[,]?/gi;

function cleanText(text: string, options: ExportOptions): string {
  if (!options.removeFillers) return text;
  return text.replace(FILLERS, "$1").replace(/\s{2,}/g, " ").replace(/\s+([,.!?])/g, "$1").trim();
}

/** Paragraphs of about 60 s, broken early at pauses of 2 s and more. */
function paragraphs(t: Transcript, options: ExportOptions): Paragraph[] {
  const out: Paragraph[] = [];
  let cur: { startMs: number; endMs: number; parts: string[] } | null = null;
  for (const s of t.segments) {
    const text = cleanText(s.text, options);
    if (!text) continue;
    if (cur && (s.startMs - cur.endMs >= 2000 || s.startMs - cur.startMs >= 60_000)) {
      out.push({ startMs: cur.startMs, text: cur.parts.join(" ") });
      cur = null;
    }
    cur ??= { startMs: s.startMs, endMs: s.endMs, parts: [] };
    cur.parts.push(text);
    cur.endMs = s.endMs;
  }
  if (cur) out.push({ startMs: cur.startMs, text: cur.parts.join(" ") });
  return out;
}

function wrap(text: string, width: number): string[] {
  const lines: string[] = [];
  let line = "";
  for (const w of text.split(/\s+/)) {
    if (line && line.length + 1 + w.length > width) {
      lines.push(line);
      line = w;
    } else line = line ? `${line} ${w}` : w;
  }
  if (line) lines.push(line);
  return lines;
}

/** Cues of at most 2 lines of 42 characters, timed in proportion to their length. */
function cues(t: Transcript, format: "srt" | "vtt", options: ExportOptions): string {
  const sep = format === "srt" ? "," : ".";
  const pieces = t.segments.flatMap((s) => {
    const lines = wrap(cleanText(s.text, options), 42);
    const chunks: string[] = [];
    for (let i = 0; i < lines.length; i += 2) chunks.push(lines.slice(i, i + 2).join("\n"));
    const total = chunks.reduce((n, c) => n + c.length, 0) || 1;
    let at = s.startMs;
    return chunks.map((text) => {
      const end = Math.round(at + ((s.endMs - s.startMs) * text.length) / total);
      const cue = { startMs: at, endMs: end, text };
      at = end;
      return cue;
    });
  });
  const body = pieces.map((c, i) => {
    const head = format === "srt" ? `${i + 1}\n` : "";
    return `${head}${cueTime(c.startMs, sep)} --> ${cueTime(c.endMs, sep)}\n${c.text}`;
  });
  return (format === "vtt" ? "WEBVTT\n\n" : "") + body.join("\n\n") + "\n";
}

/** A close approximation of core::export. */
function render(t: Transcript, format: ExportFormat, options: ExportOptions): string {
  const stamp = (p: Paragraph, bold: boolean) =>
    options.timestampsInText ? (bold ? `**[${clock(p.startMs)}]** ${p.text}` : `[${clock(p.startMs)}] ${p.text}`) : p.text;
  switch (format) {
    case "txt": {
      const body = paragraphs(t, options).map((p) => stamp(p, false));
      return [t.title, "", ...body.flatMap((p) => [p, ""])].join("\n").trimEnd() + "\n";
    }
    case "md": {
      const model = MODELS.find((m) => m.id === t.modelId)?.name ?? t.modelId;
      const date = new Date(t.createdAt * 1000).toLocaleDateString("ru-RU");
      const body = paragraphs(t, options).map((p) => stamp(p, true));
      return [`# ${t.title}`, "", `${clock(t.durationMs)} · ${model} · ${date}`, "", ...body.flatMap((p) => [p, ""])].join("\n").trimEnd() + "\n";
    }
    case "srt":
    case "vtt":
      return cues(t, format, options);
    case "json":
      return JSON.stringify(t, null, 2);
    case "docx":
      throw fail("export", "docx has no text form");
  }
}

function exportPaths(t: Transcript, formats: ExportFormat[], dir: string | null): string[] {
  const target = dir ?? (settings.outputMode === "folder" && settings.outputDir ? settings.outputDir : dirName(t.sourcePath));
  const name = stem(t.sourcePath);
  return formats.map((f) => `${target}/${name}${f === "json" ? ".transcript.json" : `.${f}`}`);
}

export const exportCommands: Record<string, Command> = {
  export_transcript: async (a) => {
    const t = findTranscript(a.id);
    await delay(350);
    return exportPaths(t, (a.formats as ExportFormat[]) ?? [], (a.dir as string | null) ?? null);
  },
  render_transcript: (a) => render(findTranscript(a.id), a.format as ExportFormat, a.options as ExportOptions),
};
