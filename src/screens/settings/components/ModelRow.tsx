import { CircleAlert, Download, RotateCcw } from "lucide-react";

import { Row } from "../../../features/settings";
import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo, ModelState } from "../../../lib/types";

export function ModelRow({
  id,
  modelId,
  models,
  error,
  onRetry,
  onChange,
  onGetModels,
}: {
  id: string;
  modelId: string;
  models: ModelState[] | null;
  /** Shown only while there is no earlier list to fall back on. */
  error: ErrorInfo | null;
  onRetry: () => void;
  onChange: (modelId: string) => void;
  onGetModels: () => void;
}) {
  const { t } = useI18n();
  const installed = (models ?? []).filter((m) => m.installed);
  const activeInstalled = installed.some((m) => m.info.id === modelId);
  const activeName = models?.find((m) => m.info.id === modelId)?.info.name ?? modelId;

  if (models !== null && installed.length === 0) {
    return (
      <Row label={t.settings.model.label}>
        <div className="settings-inline">
          <span className="faint">{t.settings.model.none}</span>
          <button className="btn btn-sm" onClick={onGetModels}>
            <Download size={14} aria-hidden />
            {t.settings.model.download}
          </button>
        </div>
      </Row>
    );
  }

  const select = (
    <select
      id={id}
      className="select settings-select"
      disabled={models === null}
      value={modelId}
      onChange={(e) => onChange(e.currentTarget.value)}
    >
      {!activeInstalled && (
        <option value={modelId}>{models ? t.settings.model.notDownloaded(activeName) : activeName}</option>
      )}
      {installed.map((m) => (
        <option key={m.info.id} value={m.info.id}>
          {m.info.name}
        </option>
      ))}
    </select>
  );

  return (
    <Row label={t.settings.model.label} htmlFor={id}>
      {models === null && error ? (
        <div className="settings-folder fade-in">
          {select}
          <div className="settings-inline">
            <span className="settings-error" role="alert">
              <CircleAlert size={14} aria-hidden />
              {describeError(t, error)}
            </span>
            <button className="btn btn-quiet btn-sm" onClick={onRetry}>
              <RotateCcw size={14} aria-hidden />
              {t.settings.retry}
            </button>
          </div>
        </div>
      ) : (
        select
      )}
    </Row>
  );
}
