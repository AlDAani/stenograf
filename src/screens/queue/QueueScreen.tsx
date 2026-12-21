import { useRef } from "react";

import type { ScreenProps } from "../../lib/nav";
import { DropZone } from "./components/DropZone";
import { QueueError } from "./components/QueueError";
import { QueueHeader } from "./components/QueueHeader";
import { QueueList } from "./components/QueueList";
import { QueueSkeleton } from "./components/QueueSkeleton";
import { useJobReorder } from "./hooks/useJobReorder";
import { useModelNames } from "./hooks/useModelNames";
import { useQueueActions } from "./hooks/useQueueActions";
import { isSettled, queueStore, useQueue } from "../../features/queue";
import "./QueueScreen.css";

export default function QueueScreen({ nav }: ScreenProps) {
  const { jobs, running, loaded, error } = useQueue();
  const modelNames = useModelNames();
  const actions = useQueueActions(nav, running);
  const bodyRef = useRef<HTMLDivElement>(null);
  const listRef = useRef<HTMLOListElement>(null);
  const reorder = useJobReorder(jobs, bodyRef, listRef, actions.run);

  const body = !loaded ? (
    <QueueSkeleton />
  ) : error && jobs.length === 0 ? (
    <QueueError error={error} onRetry={() => void queueStore.reload()} />
  ) : jobs.length === 0 ? (
    <DropZone busy={actions.busy} onFiles={actions.addFiles} onFolder={actions.addFolder} />
  ) : (
    <QueueList jobs={jobs} modelNames={modelNames} handlers={actions.rowHandlers} reorder={reorder} listRef={listRef} />
  );

  return (
    <div className="queue">
      <QueueHeader
        jobs={jobs}
        running={running}
        busy={actions.busy}
        canStart={jobs.some((j) => j.status === "queued")}
        canClear={jobs.some(isSettled)}
        onAddFiles={actions.addFiles}
        onAddFolder={actions.addFolder}
        onToggleRunning={actions.toggleRunning}
        onClearSettled={actions.clearSettled}
      />
      <div className="queue-body scroll" ref={bodyRef} onScroll={reorder.onBodyScroll}>
        {body}
      </div>
    </div>
  );
}
