import { AudioLines, Download, X } from "lucide-react";

import { describeError, useI18n } from "../../../i18n";
import type { DownloadProgress, ErrorInfo, ModelState } from "../../../lib/types";
import type { ModelActions } from "../hooks/useModelsScreen";
import { modelDescription } from "../utils/description";
import { DownloadProgressRow } from "./DownloadProgressRow";
import { ModelMeta } from "./ModelMeta";
import "./ModelCard.css";
import "./FirstRunCard.css";

export function FirstRunCard({
  model,
  progress,
  error,
  actions,
}: {
  model: ModelState;
  progress: DownloadProgress | null;
  error: ErrorInfo | null;
  actions: ModelActions;
}) {
  const { t } = useI18n();
  const { info } = model;
  const description = modelDescription(t, info.id);

  return (
    <section className="card models-hero fade-in" aria-label={t.models.firstModel}>
      <div className="models-hero-icon" aria-hidden>
        <AudioLines size={26} />
      </div>
      <div className="models-hero-body">
        <div className="models-card-head">
          <h2 className="models-hero-name">{info.name}</h2>
          {info.recommended && <span className="badge badge-accent">{t.models.recommended}</span>}
        </div>
        {description && <p className="models-hero-desc">{description}</p>}
        <ModelMeta info={info} />
        {progress ? (
          <div className="models-hero-progress">
            <DownloadProgressRow progress={progress} fallbackTotal={info.sizeBytes} />
            <button className="btn btn-quiet btn-sm" onClick={() => actions.cancel(info.id)}>
              <X size={14} aria-hidden />
              {t.models.cancel}
            </button>
          </div>
        ) : (
          <div className="models-hero-actions">
            <button className="btn btn-primary models-hero-btn" onClick={() => actions.download(info.id)} autoFocus>
              <Download size={16} aria-hidden />
              {t.models.downloadNamed(info.name)}
            </button>
          </div>
        )}
        {error && !progress && (
          <p className="models-error fade-in" role="alert">
            {describeError(t, error)}
          </p>
        )}
      </div>
    </section>
  );
}
