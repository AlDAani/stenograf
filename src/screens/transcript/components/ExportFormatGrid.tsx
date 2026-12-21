import { Check } from "lucide-react";
import { useI18n } from "../../../i18n";
import type { ExportFormat } from "../../../lib/types";
import { EXPORT_FORMATS } from "../utils/exportFormats";

export function ExportFormatGrid({ selected, onToggle }: { selected: ExportFormat[]; onToggle: (f: ExportFormat) => void }) {
  const { t } = useI18n();
  return (
    <div className="transcript-export-formats" role="group" aria-label={t.transcript.formats}>
      {EXPORT_FORMATS.map((f) => {
        const on = selected.includes(f.id);
        return (
          <button
            key={f.id}
            type="button"
            className={`transcript-export-format${on ? " is-on" : ""}`}
            aria-pressed={on}
            onClick={() => onToggle(f.id)}
          >
            <span className="transcript-export-check" aria-hidden>
              {on && <Check size={12} strokeWidth={3} />}
            </span>
            {f.label}
          </button>
        );
      })}
    </div>
  );
}
