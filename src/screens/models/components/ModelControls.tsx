import type { Ref } from "react";
import { Download, Trash2, X } from "lucide-react";

import { useI18n } from "../../../i18n";
import type { ModelState } from "../../../lib/types";
import type { ModelActions } from "../hooks/useModelsScreen";
import { DeleteConfirm } from "./DeleteConfirm";

export function ModelControls({
  model,
  downloading,
  confirming,
  active,
  busy,
  canActivate,
  actions,
  deleteRef,
}: {
  model: ModelState;
  downloading: boolean;
  confirming: boolean;
  active: boolean;
  busy: boolean;
  canActivate: boolean;
  actions: ModelActions;
  deleteRef: Ref<HTMLButtonElement>;
}) {
  const { t } = useI18n();
  const { info, installed } = model;

  if (downloading) {
    return (
      <button className="btn btn-quiet" onClick={() => actions.cancel(info.id)}>
        <X size={15} aria-hidden />
        {t.models.cancel}
      </button>
    );
  }
  if (!installed) {
    return (
      <button className="btn" onClick={() => actions.download(info.id)}>
        <Download size={15} aria-hidden />
        {t.models.download}
      </button>
    );
  }
  if (confirming) return <DeleteConfirm id={info.id} busy={busy} actions={actions} />;
  return (
    <>
      {!active && (
        <button className="btn" disabled={busy || !canActivate} onClick={() => actions.activate(info.id)}>
          {t.models.makeActive}
        </button>
      )}
      <button
        ref={deleteRef}
        className="btn btn-quiet btn-icon models-delete"
        aria-label={t.models.deleteNamed(info.name)}
        title={t.models.delete}
        disabled={busy}
        onClick={() => actions.askDelete(info.id)}
      >
        <Trash2 size={15} aria-hidden />
      </button>
    </>
  );
}
