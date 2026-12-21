import { useRef } from "react";
import { Plus } from "lucide-react";

import { useI18n } from "../../../../i18n";
import type { Replacement } from "../../../../lib/types";
import { useReplacementRows } from "../../hooks/useReplacementRows";
import { ReplacementRow } from "./ReplacementRow";
import "./ReplacementsEditor.css";

export function ReplacementsEditor({
  initial,
  onChange,
}: {
  /** Read once on mount; afterwards the table owns its rows. */
  initial: Replacement[];
  onChange: (valid: Replacement[]) => void;
}) {
  const { t } = useI18n();
  const r = t.settings.replacements;
  const tableRef = useRef<HTMLDivElement>(null);
  const { rows, patch, add, touch, remove, onEnter, invalidCount } = useReplacementRows(initial, onChange, tableRef);

  return (
    <div className="settings-repl" ref={tableRef}>
      {rows.length > 0 ? (
        <div className="settings-repl-table" role="table" aria-label={r.table}>
          <div className="settings-repl-head" role="row">
            <span role="columnheader">{r.from}</span>
            <span role="columnheader">{r.to}</span>
            <span role="columnheader" className="settings-repl-center">
              {r.wholeWord}
            </span>
            <span role="columnheader" className="settings-repl-center">
              {r.caseSensitive}
            </span>
            <span role="columnheader" aria-label={r.remove} />
          </div>
          {rows.map((row, i) => (
            <ReplacementRow
              key={row.key}
              row={row}
              index={i}
              onPatch={(p) => patch(row.key, p)}
              onTouch={() => touch(row.key)}
              onRemove={() => remove(row.key)}
              onEnter={(e) => onEnter(e, row)}
            />
          ))}
        </div>
      ) : (
        <div className="settings-repl-empty faint">{r.empty}</div>
      )}
      <div className="settings-repl-foot">
        <button type="button" className="btn btn-sm" onClick={add}>
          <Plus size={14} aria-hidden />
          {r.add}
        </button>
        {invalidCount > 0 && (
          <span className="settings-error fade-in" role="alert">
            {r.fillFrom}
          </span>
        )}
      </div>
    </div>
  );
}
