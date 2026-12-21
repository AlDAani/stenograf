import { useEffect, useRef } from "react";

import { useI18n } from "../../../i18n";
import type { ModelActions } from "../hooks/useModelsScreen";

/** Focus starts on Delete so Enter confirms; Escape backs out. */
export function DeleteConfirm({ id, busy, actions }: { id: string; busy: boolean; actions: ModelActions }) {
  const { t } = useI18n();
  const confirmRef = useRef<HTMLButtonElement>(null);
  useEffect(() => confirmRef.current?.focus(), []);
  return (
    <div
      className="models-confirm fade-in"
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          e.stopPropagation();
          actions.askDelete(null);
        }
      }}
    >
      <span className="models-confirm-label">{t.models.deleteQuestion}</span>
      <button ref={confirmRef} className="btn btn-sm btn-danger" disabled={busy} onClick={() => actions.confirmDelete(id)}>
        {t.models.delete}
      </button>
      <button className="btn btn-sm btn-quiet" disabled={busy} onClick={() => actions.askDelete(null)}>
        {t.models.cancel}
      </button>
    </div>
  );
}
