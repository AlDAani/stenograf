import { AudioLines, Film } from "lucide-react";
import { memo, type CSSProperties, type KeyboardEvent, type PointerEvent } from "react";

import { describeError, useI18n } from "../../../../i18n";
import { dirName } from "../../../../lib/format";
import type { Job, JobStatus } from "../../../../lib/types";
import type { RowHandlers } from "../../hooks/useQueueActions";
import { isActive } from "../../../../features/queue";
import { isAudio, shortFolder } from "../../utils/paths";
import type { RowDrag } from "../../utils/reorder";
import { JobRowActions } from "./JobRowActions";
import { JobRowGrip } from "./JobRowGrip";
import { JobRowProgress } from "./JobRowProgress";
import "./JobRow.css";

const BADGE: Record<JobStatus, string> = {
  queued: "badge",
  decoding: "badge badge-accent",
  transcribing: "badge badge-accent",
  done: "badge badge-success",
  failed: "badge badge-danger",
  canceled: "badge",
  skipped: "badge",
};

interface Props {
  job: Job;
  modelName: string;
  drag: RowDrag | null;
  handlers: RowHandlers;
  onGripDown?: (e: PointerEvent<HTMLButtonElement>, job: Job) => void;
  onGripKey?: (e: KeyboardEvent<HTMLButtonElement>, job: Job) => void;
}

function JobRowImpl({ job, modelName, drag, handlers, onGripDown, onGripKey }: Props) {
  const { t, fmt } = useI18n();
  const active = isActive(job);
  const done = job.status === "done";
  const tookSecs = done && job.startedAt && job.finishedAt ? job.finishedAt - job.startedAt : null;
  const problem = job.status === "failed" ? job.error : done ? job.warning : null;
  const open = () => handlers.open(job);

  const style: CSSProperties | undefined = drag ? { transform: `translateY(${drag.offset}px)` } : undefined;
  // Only rows added a moment ago fade in; reordered rows must not replay it.
  const fresh = Date.now() / 1000 - job.addedAt < 3;
  const cls = ["queue-row", `queue-row-${job.status}`, fresh && "is-new", drag?.lifted && "is-lifted", drag && !drag.lifted && "is-shifting"]
    .filter(Boolean)
    .join(" ");

  return (
    <li className={cls} style={style} data-job-id={job.id} onDoubleClick={done ? open : undefined}>
      <JobRowGrip job={job} onGripDown={onGripDown} onGripKey={onGripKey} />

      <span className="queue-row-icon" aria-hidden>
        {isAudio(job.sourcePath) ? <AudioLines size={17} /> : <Film size={17} />}
      </span>

      <div className="queue-row-main">
        <div className="queue-row-titleline">
          {done ? (
            <button type="button" className="queue-row-title queue-row-title-link" onClick={open} title={job.sourcePath}>
              {job.title}
            </button>
          ) : (
            <span className="queue-row-title" title={job.sourcePath}>
              {job.title}
            </span>
          )}
        </div>
        <div className="queue-row-meta">
          <span className="queue-row-folder" title={dirName(job.sourcePath)}>
            {shortFolder(job.sourcePath)}
          </span>
          {job.durationMs != null && <span className="queue-row-fact tabular">{fmt.clock(job.durationMs)}</span>}
          <span className="queue-row-fact">{modelName}</span>
          {tookSecs != null && tookSecs > 0 && <span className="queue-row-fact tabular">{t.queue.took(fmt.duration(tookSecs * 1000))}</span>}
        </div>

        {active && <JobRowProgress job={job} />}

        {job.status === "transcribing" && job.partialText && (
          <p className="queue-row-partial selectable" aria-live="off">
            <span>{job.partialText.slice(-320)}</span>
          </p>
        )}

        {problem && <p className={`queue-row-error selectable${done ? " is-warning" : ""}`}>{describeError(t, problem)}</p>}
      </div>

      <span className={`${BADGE[job.status]} queue-row-badge`}>{t.queue.status[job.status]}</span>

      <JobRowActions job={job} handlers={handlers} />
    </li>
  );
}

export const JobRow = memo(JobRowImpl);
