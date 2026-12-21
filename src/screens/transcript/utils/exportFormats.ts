import type { ExportFormat } from "../../../lib/types";

export const EXPORT_FORMATS: { id: ExportFormat; label: string }[] = [
  { id: "txt", label: "TXT" },
  { id: "md", label: "Markdown" },
  { id: "srt", label: "SRT" },
  { id: "vtt", label: "VTT" },
  { id: "docx", label: "DOCX" },
  { id: "json", label: "JSON" },
];

const ORDER = EXPORT_FORMATS.map((f) => f.id);

export function inMenuOrder(list: readonly unknown[]): ExportFormat[] {
  return ORDER.filter((id) => list.includes(id));
}

export function fallbackFormats(defaults: ExportFormat[]): ExportFormat[] {
  const ok = inMenuOrder(defaults);
  return ok.length > 0 ? ok : ["txt"];
}

export function toggleFormat(formats: ExportFormat[], id: ExportFormat): ExportFormat[] {
  return formats.includes(id) ? formats.filter((f) => f !== id) : ORDER.filter((f) => f === id || formats.includes(f));
}
