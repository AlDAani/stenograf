import { LoaderCircle, Trash } from "lucide-react";
import { describeError, useI18n } from "../../../i18n";
import type { DeleteConfirm } from "../hooks/useDeleteConfirm";

export function DeleteControl({ title, confirm }: { title: string; confirm: DeleteConfirm }) {
  const { t } = useI18n();
  return (
    <div
      className="library-item-actions"
      onKeyDown={(e) => {
        if (e.key === "Escape" && confirm.confirming) {
          e.stopPropagation();
          confirm.cancel();
        }
      }}
    >
      {confirm.confirming ? (
        <div className="library-confirm fade-in" role="group" aria-label={t.library.deleteGroup}>
          {confirm.error && <span className="library-confirm-error">{describeError(t, confirm.error)}</span>}
          <button type="button" className="btn btn-sm btn-danger" disabled={confirm.busy} onClick={confirm.confirm}>
            {confirm.busy ? <LoaderCircle size={13} className="library-spin" /> : null}
            {t.library.delete}
          </button>
          <button ref={confirm.cancelRef} type="button" className="btn btn-sm btn-quiet" disabled={confirm.busy} onClick={confirm.cancel}>
            {t.library.cancel}
          </button>
        </div>
      ) : (
        <button
          ref={confirm.trashRef}
          type="button"
          className="btn btn-quiet btn-icon btn-sm library-item-delete"
          aria-label={t.library.deleteItem(title)}
          title={t.library.delete}
          onClick={confirm.ask}
        >
          <Trash size={15} />
        </button>
      )}
    </div>
  );
}
