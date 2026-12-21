import { useCallback, useEffect, useId, useRef, useState } from "react";
import { ChevronDown, Download } from "lucide-react";
import { useI18n } from "../../../i18n";
import type { ExportFormat, ExportOptions } from "../../../lib/types";
import { useDismiss } from "../hooks/useDismiss";
import { useExportFormats } from "../hooks/useExportFormats";
import { useExportRun } from "../hooks/useExportRun";
import { ExportPanel } from "./ExportPanel";
import "./ExportMenu.css";

interface Props {
  transcriptId: string;
  options: ExportOptions;
  defaultFormats: ExportFormat[];
}

export function ExportMenu({ transcriptId, options, defaultFormats }: Props) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const panelId = useId();
  const { formats, toggle } = useExportFormats(defaultFormats);
  const { phase, run, reset } = useExportRun(transcriptId, options);

  const dismiss = useCallback((byKey: boolean) => {
    setOpen(false);
    if (byKey) buttonRef.current?.focus();
  }, []);
  useDismiss(open, rootRef, dismiss);

  useEffect(() => {
    if (open) requestAnimationFrame(() => panelRef.current?.querySelector<HTMLElement>("button")?.focus());
  }, [open]);

  return (
    <div className="transcript-export" ref={rootRef}>
      <button
        ref={buttonRef}
        type="button"
        className="btn"
        aria-expanded={open}
        aria-controls={open ? panelId : undefined}
        aria-haspopup="dialog"
        onClick={() => setOpen((o) => !o)}
      >
        <Download size={15} />
        {t.transcript.export}
        <ChevronDown size={14} className={`transcript-export-chevron${open ? " is-open" : ""}`} />
      </button>
      {open && (
        <ExportPanel
          ref={panelRef}
          id={panelId}
          formats={formats}
          phase={phase}
          onToggle={(f) => {
            toggle(f);
            reset();
          }}
          onRun={(chooseFolder) => void run(formats, chooseFolder)}
        />
      )}
    </div>
  );
}
