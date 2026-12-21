import type { KeyboardEvent } from "react";
import { X } from "lucide-react";

import { useI18n } from "../../../../i18n";
import { isValid, type EditorRow } from "../../utils/replacementRows";

export function ReplacementRow({
  row,
  index,
  onPatch,
  onTouch,
  onRemove,
  onEnter,
}: {
  row: EditorRow;
  index: number;
  onPatch: (patch: Partial<EditorRow>) => void;
  onTouch: () => void;
  onRemove: () => void;
  onEnter: (e: KeyboardEvent<HTMLInputElement>) => void;
}) {
  const { t } = useI18n();
  const r = t.settings.replacements;
  const n = index + 1;
  const bad = row.touched && !isValid(row);

  return (
    <div className="settings-repl-row fade-in" role="row">
      <span role="cell">
        <input
          className={`input settings-repl-input${bad ? " settings-input-invalid" : ""}`}
          data-from-key={row.key}
          value={row.from}
          placeholder={r.from}
          aria-label={r.fromRow(n)}
          aria-invalid={bad}
          spellCheck={false}
          onChange={(e) => onPatch({ from: e.currentTarget.value })}
          onBlur={() => !row.touched && onTouch()}
          onKeyDown={onEnter}
        />
      </span>
      <span role="cell">
        <input
          className="input settings-repl-input"
          value={row.to}
          placeholder={r.to}
          aria-label={r.toRow(n)}
          spellCheck={false}
          onChange={(e) => onPatch({ to: e.currentTarget.value })}
          onKeyDown={onEnter}
        />
      </span>
      <span role="cell" className="settings-repl-center">
        <input
          type="checkbox"
          className="settings-check"
          checked={row.wholeWord}
          aria-label={r.wholeWordRow(n)}
          onChange={(e) => onPatch({ wholeWord: e.currentTarget.checked })}
        />
      </span>
      <span role="cell" className="settings-repl-center">
        <input
          type="checkbox"
          className="settings-check"
          checked={row.caseSensitive}
          aria-label={r.caseSensitiveRow(n)}
          onChange={(e) => onPatch({ caseSensitive: e.currentTarget.checked })}
        />
      </span>
      <span role="cell">
        <button
          type="button"
          className="btn btn-quiet btn-sm btn-icon settings-repl-remove"
          aria-label={r.removeRow(n)}
          title={r.remove}
          onClick={onRemove}
        >
          <X size={16} aria-hidden />
        </button>
      </span>
    </div>
  );
}
