import { FileText, RotateCcw, Square, Trash, X } from "lucide-react";

import { useI18n } from "../../../../i18n";
import type { Job } from "../../../../lib/types";
import type { RowHandlers } from "../../hooks/useQueueActions";
import { isActive } from "../../../../features/queue";
import { RowIconButton } from "./RowIconButton";

export function JobRowActions({ job, handlers }: { job: Job; handlers: RowHandlers }) {
  const { t } = useI18n();
  const active = isActive(job);
  // retry_job bypasses skip-unchanged, so a skipped file can be redone (e.g. with another model).
  // Done jobs get no retry: it would overwrite a transcript that may have been edited.
  const retryLabel =
    job.status === "failed" || job.status === "canceled" ? t.queue.retry : job.status === "skipped" ? t.queue.transcribeAgain : null;

  return (
    <div className="queue-row-actions">
      {job.status === "done" && (
        <RowIconButton label={t.queue.open} className="queue-open" onClick={() => handlers.open(job)}>
          <FileText size={15} />
        </RowIconButton>
      )}
      {active && (
        <RowIconButton label={t.queue.stop} onClick={() => handlers.cancel(job)}>
          <Square size={13} />
        </RowIconButton>
      )}
      {retryLabel && (
        <RowIconButton label={retryLabel} onClick={() => handlers.retry(job)}>
          <RotateCcw size={14} />
        </RowIconButton>
      )}
      {!active && (
        <RowIconButton label={t.queue.remove} className="queue-remove" onClick={() => handlers.remove(job)}>
          {job.status === "queued" ? <X size={15} /> : <Trash size={14} />}
        </RowIconButton>
      )}
    </div>
  );
}
