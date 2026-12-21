import type { ExportFormat } from "../../../lib/types";

/** GigaAM-v4 tells Russian from English by itself, so the language choice does not apply to it. */
export const BILINGUAL_MODEL = "gigaam-v4";

export const SPEECH_LANGUAGES = ["auto", "ru", "en", "uk", "kk", "de", "fr", "es"] as const;
export type SpeechLanguage = (typeof SPEECH_LANGUAGES)[number];

export const isSpeechLanguage = (value: string): value is SpeechLanguage =>
  (SPEECH_LANGUAGES as readonly string[]).includes(value);

export const EXPORT_FORMATS: ExportFormat[] = ["txt", "md", "srt", "vtt", "docx", "json"];

/** Keeps the canonical order so the saved list does not depend on click order. */
export function toggleFormat(selected: ExportFormat[], format: ExportFormat): ExportFormat[] {
  const on = selected.includes(format);
  return EXPORT_FORMATS.filter((f) => (f === format ? !on : selected.includes(f)));
}
