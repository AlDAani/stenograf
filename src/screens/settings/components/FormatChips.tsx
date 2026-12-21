import { useI18n } from "../../../i18n";
import type { ExportFormat } from "../../../lib/types";
import { EXPORT_FORMATS, toggleFormat } from "../utils/options";
import "./FormatChips.css";

export function FormatChips({ value, onChange }: { value: ExportFormat[]; onChange: (formats: ExportFormat[]) => void }) {
  const { t } = useI18n();
  return (
    <div className="settings-chips fade-in" role="group" aria-label={t.settings.output.formats}>
      {EXPORT_FORMATS.map((format) => (
        <button
          key={format}
          type="button"
          className="settings-chip"
          aria-pressed={value.includes(format)}
          onClick={() => onChange(toggleFormat(value, format))}
        >
          {format.toUpperCase()}
        </button>
      ))}
    </div>
  );
}
