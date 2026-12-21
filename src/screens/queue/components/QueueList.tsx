import type { RefObject } from "react";

import type { Job } from "../../../lib/types";
import type { JobReorder } from "../hooks/useJobReorder";
import type { RowHandlers } from "../hooks/useQueueActions";
import { JobRow } from "./JobRow";
import "./QueueList.css";

interface Props {
  jobs: Job[];
  modelNames: Map<string, string>;
  handlers: RowHandlers;
  reorder: JobReorder;
  listRef: RefObject<HTMLOListElement | null>;
}

export function QueueList({ jobs, modelNames, handlers, reorder, listRef }: Props) {
  const cls = `queue-list${reorder.dragging ? " is-dragging" : ""}${reorder.dropping ? " is-dropping" : ""}`;
  return (
    <ol
      ref={listRef}
      className={cls}
      onPointerMove={reorder.onPointerMove}
      onPointerUp={reorder.onPointerUp}
      onPointerCancel={reorder.onPointerCancel}
    >
      {jobs.map((job) => (
        <JobRow
          key={job.id}
          job={job}
          modelName={modelNames.get(job.modelId) ?? job.modelId}
          drag={reorder.rowDrag(job.id)}
          handlers={handlers}
          onGripDown={reorder.onGripDown}
          onGripKey={reorder.onGripKey}
        />
      ))}
    </ol>
  );
}
