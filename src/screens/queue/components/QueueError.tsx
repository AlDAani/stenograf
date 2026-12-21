import { RotateCcw } from "lucide-react";

import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo } from "../../../lib/types";
import "./QueueError.css";

export function QueueError({ error, onRetry }: { error: ErrorInfo; onRetry: () => void }) {
  const { t } = useI18n();
  return (
    <div className="empty queue-error">
      <p>{describeError(t, error)}</p>
      <button type="button" className="btn" onClick={onRetry}>
        <RotateCcw size={15} />
        {t.common.retry}
      </button>
    </div>
  );
}
