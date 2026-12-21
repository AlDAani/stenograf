import { GripVertical } from "lucide-react";
import type { KeyboardEvent, PointerEvent } from "react";

import { useI18n } from "../../../../i18n";
import type { Job } from "../../../../lib/types";

interface Props {
  job: Job;
  onGripDown?: (e: PointerEvent<HTMLButtonElement>, job: Job) => void;
  onGripKey?: (e: KeyboardEvent<HTMLButtonElement>, job: Job) => void;
}

export function JobRowGrip({ job, onGripDown, onGripKey }: Props) {
  const { t } = useI18n();
  if (job.status !== "queued" || !onGripDown) return <span className="queue-grip queue-grip-empty" aria-hidden />;
  return (
    <button
      type="button"
      className="queue-grip"
      data-grip-id={job.id}
      aria-label={t.queue.move(job.title)}
      title={t.queue.moveHint}
      onPointerDown={(e) => onGripDown(e, job)}
      onKeyDown={(e) => onGripKey?.(e, job)}
    >
      <GripVertical size={14} />
    </button>
  );
}
