import { useRef } from "react";
import { Check } from "lucide-react";

import { describeError, useI18n } from "../../../i18n";
import type { DownloadProgress, ErrorInfo, ModelState } from "../../../lib/types";
import { useFocusAfterConfirm } from "../hooks/useFocusAfterConfirm";
import type { ModelActions } from "../hooks/useModelsScreen";
import { modelDescription } from "../utils/description";
import { DownloadProgressRow } from "./DownloadProgressRow";
import { ModelControls } from "./ModelControls";
import { ModelMeta } from "./ModelMeta";
import "./ModelCard.css";

interface Props {
  model: ModelState;
  progress: DownloadProgress | null;
  error: ErrorInfo | null;
  active: boolean;
  confirming: boolean;
  busy: boolean;
  /** False until settings have loaded: without them no model can be made active. */
  canActivate: boolean;
  actions: ModelActions;
}

export function ModelCard({ model, progress, error, active, confirming, busy, canActivate, actions }: Props) {
  const { t } = useI18n();
  const { info, installed } = model;
  const downloading = progress !== null;
  const showConfirm = !downloading && installed && confirming;
  const cardRef = useRef<HTMLElement>(null);
  const deleteRef = useRef<HTMLButtonElement>(null);
  useFocusAfterConfirm(showConfirm, cardRef, deleteRef);
  const description = modelDescription(t, info.id);

  return (
    <article ref={cardRef} className={`card models-card${active ? " models-card-active" : ""}`}>
      <div className="models-card-main">
        <div className="models-card-head">
          <h2 className="models-card-name">{info.name}</h2>
          {info.recommended && <span className="badge badge-accent">{t.models.recommended}</span>}
          {installed && active && (
            <span className="badge badge-success">
              <Check size={12} aria-hidden />
              {t.models.active}
            </span>
          )}
          {installed && !active && <span className="badge">{t.models.downloaded}</span>}
        </div>
        {description && <p className="models-card-desc">{description}</p>}
        <ModelMeta info={info} />
        {progress && <DownloadProgressRow progress={progress} fallbackTotal={info.sizeBytes} />}
        {error && !downloading && (
          <p className="models-error fade-in" role="alert">
            {describeError(t, error)}
          </p>
        )}
      </div>
      <div className="models-card-actions">
        <ModelControls
          model={model}
          downloading={downloading}
          confirming={showConfirm}
          active={active}
          busy={busy}
          canActivate={canActivate}
          actions={actions}
          deleteRef={deleteRef}
        />
      </div>
    </article>
  );
}
