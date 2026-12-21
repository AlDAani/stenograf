import { useState } from "react";
import type { ExportFormat } from "../../../lib/types";
import { fallbackFormats, inMenuOrder, toggleFormat } from "../utils/exportFormats";

const STORAGE_KEY = "stenograf.export.formats";

function readStored(): ExportFormat[] | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const parsed: unknown = raw ? JSON.parse(raw) : null;
    if (!Array.isArray(parsed)) return null;
    const ok = inMenuOrder(parsed);
    return ok.length > 0 ? ok : null;
  } catch {
    return null;
  }
}

/**
 * Only the user's own choice is kept. Until there is one the formats follow
 * `defaults` on every render, so settings that load after the transcript
 * still take effect.
 */
export function useExportFormats(defaults: ExportFormat[]) {
  const [chosen, setChosen] = useState<ExportFormat[] | null>(readStored);
  const formats = chosen ?? fallbackFormats(defaults);

  const toggle = (id: ExportFormat) => {
    const next = toggleFormat(formats, id);
    setChosen(next);
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      return;
    }
  };

  return { formats, toggle };
}
