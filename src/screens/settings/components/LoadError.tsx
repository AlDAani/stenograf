import { CircleAlert, RotateCcw } from "lucide-react";

import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo } from "../../../lib/types";

export function LoadError({ error, onRetry }: { error: ErrorInfo; onRetry: () => void }) {
  const { t } = useI18n();
  return (
    <div className="card settings-load-error fade-in" role="alert">
      <CircleAlert size={18} aria-hidden />
      <span>{describeError(t, error)}</span>
      <button className="btn btn-sm" onClick={onRetry}>
        <RotateCcw size={14} aria-hidden />
        {t.settings.retry}
      </button>
    </div>
  );
}
