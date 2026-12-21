import type { Ref } from "react";
import { FolderOpen, LoaderCircle } from "lucide-react";
import { describeError, useI18n } from "../../../i18n";
import type { ExportFormat } from "../../../lib/types";
import type { ExportPhase } from "../hooks/useExportRun";
import { ExportFormatGrid } from "./ExportFormatGrid";
import { ExportResult } from "./ExportResult";

interface Props {
  ref: Ref<HTMLDivElement>;
  id: string;
  formats: ExportFormat[];
  phase: ExportPhase;
  onToggle: (f: ExportFormat) => void;
  onRun: (chooseFolder: boolean) => void;
}

export function ExportPanel({ ref, id, formats, phase, onToggle, onRun }: Props) {
  const { t } = useI18n();
  const disabled = phase.kind === "busy" || formats.length === 0;

  return (
    <div ref={ref} id={id} className="transcript-export-panel card" role="dialog" aria-label={t.transcript.export}>
      <ExportFormatGrid selected={formats} onToggle={onToggle} />
      <div className="transcript-export-actions">
        <button type="button" className="btn btn-primary" disabled={disabled} onClick={() => onRun(false)}>
          {phase.kind === "busy" ? <LoaderCircle size={14} className="transcript-spin" /> : null}
          {t.transcript.save}
        </button>
        <button type="button" className="btn" disabled={disabled} onClick={() => onRun(true)}>
          <FolderOpen size={15} />
          {t.transcript.toFolder}
        </button>
      </div>
      {phase.kind === "error" && <div className="transcript-export-error fade-in">{describeError(t, phase.error)}</div>}
      {phase.kind === "done" && phase.paths.length > 0 && <ExportResult paths={phase.paths} />}
    </div>
  );
}
