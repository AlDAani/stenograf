import { useState } from "react";
import { toErrorInfo, useI18n } from "../../../i18n";
import { api, native } from "../../../lib/api";
import type { ErrorInfo, ExportFormat, ExportOptions } from "../../../lib/types";

export type ExportPhase =
  | { kind: "idle" }
  | { kind: "busy" }
  | { kind: "done"; paths: string[] }
  | { kind: "error"; error: ErrorInfo };

export function useExportRun(transcriptId: string, options: ExportOptions) {
  const { t } = useI18n();
  const [phase, setPhase] = useState<ExportPhase>({ kind: "idle" });

  const run = async (formats: ExportFormat[], chooseFolder: boolean) => {
    let dir: string | null = null;
    if (chooseFolder) {
      dir = await native.pickFolder(t.transcript.exportFolder).catch(() => null);
      if (dir == null) return;
    }
    setPhase({ kind: "busy" });
    try {
      setPhase({ kind: "done", paths: await api.exportTranscript(transcriptId, formats, dir, options) });
    } catch (e) {
      setPhase({ kind: "error", error: toErrorInfo(e) });
    }
  };

  const reset = () => setPhase((p) => (p.kind === "busy" ? p : { kind: "idle" }));

  return { phase, run, reset };
}
