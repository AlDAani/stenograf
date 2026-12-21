import { useI18n } from "../../../i18n";
import type { DownloadProgress } from "../../../lib/types";
import { progressStats } from "../utils/progress";

export function DownloadProgressRow({ progress, fallbackTotal }: { progress: DownloadProgress; fallbackTotal: number }) {
  const { t, fmt } = useI18n();
  const { total, ratio, etaMs, verifying } = progressStats(progress, fallbackTotal);

  return (
    <div className="models-progress fade-in">
      <div
        className={`progress${verifying ? " indeterminate" : ""}`}
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={verifying ? undefined : Math.round(ratio * 100)}
      >
        <span style={{ width: `${ratio * 100}%` }} />
      </div>
      <div className="models-progress-meta tabular">
        {verifying ? (
          <span>{t.models.verifying}</span>
        ) : (
          <>
            <span>{t.models.received(fmt.bytes(progress.receivedBytes), fmt.bytes(total))}</span>
            {progress.speedBps > 0 && <span className="faint">{fmt.speed(progress.speedBps)}</span>}
            {etaMs !== null && <span className="faint">{t.models.timeLeft(fmt.duration(etaMs))}</span>}
          </>
        )}
      </div>
    </div>
  );
}
