import { useMemo } from "react";

import { useI18n } from "../../../i18n";
import type { Job } from "../../../lib/types";
import { isFinished, queueEtaMs } from "../../../features/queue";
import { formatEta } from "../utils/eta";

export function QueueSummary({ jobs }: { jobs: Job[] }) {
  const { t, fmt } = useI18n();
  const s = useMemo(
    () => ({
      count: jobs.length,
      finished: jobs.filter(isFinished).length,
      failed: jobs.filter((j) => j.status === "failed").length,
      total: jobs.reduce((ms, j) => ms + (j.durationMs ?? 0), 0),
      eta: queueEtaMs(jobs),
    }),
    [jobs],
  );

  return (
    <div className="queue-summary tabular" data-tauri-drag-region>
      <span data-tauri-drag-region>{t.queue.files(s.count, fmt.number(s.count))}</span>
      <span data-tauri-drag-region>{t.queue.finished(fmt.number(s.finished))}</span>
      {s.failed > 0 && (
        <span className="queue-summary-failed" data-tauri-drag-region>
          {t.queue.failed(s.failed, fmt.number(s.failed))}
        </span>
      )}
      {s.total > 0 && <span data-tauri-drag-region>{fmt.duration(s.total)}</span>}
      {s.eta != null && <span data-tauri-drag-region>{t.queue.remaining(formatEta(s.eta, t, fmt))}</span>}
    </div>
  );
}
