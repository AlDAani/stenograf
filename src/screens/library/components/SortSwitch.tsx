import { useI18n } from "../../../i18n";
import type { Sort } from "../utils/sort";

export function SortSwitch({ value, onChange }: { value: Sort; onChange: (s: Sort) => void }) {
  const { t } = useI18n();
  return (
    <div className="segmented" role="group" aria-label={t.library.sort}>
      <button type="button" aria-pressed={value === "date"} onClick={() => onChange("date")}>
        {t.library.sortDate}
      </button>
      <button type="button" aria-pressed={value === "title"} onClick={() => onChange("title")}>
        {t.library.sortTitle}
      </button>
    </div>
  );
}
