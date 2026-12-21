import { useI18n } from "../../../../i18n";
import type { Job } from "../../../../lib/types";
import { stageEtaMs } from "../../../../features/queue";
import { formatEta } from "../../utils/eta";

export function JobRowProgress({ job }: { job: Job }) {
  const { t, fmt } = useI18n();
  const pct = Math.round(Math.max(0, Math.min(1, job.progress)) * 100);
  const eta = job.progress < 0.995 ? stageEtaMs(job) : null;
  return (
    <div className="queue-row-progress">
      <div
        className="progress"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={pct}
        aria-label={t.queue.status[job.status]}
      >
        <span style={{ width: `${pct}%` }} />
      </div>
      <span className="queue-row-pct tabular">
        {pct}%{eta != null && <span className="faint"> · {t.queue.left(formatEta(eta, t, fmt))}</span>}
      </span>
    </div>
  );
}
