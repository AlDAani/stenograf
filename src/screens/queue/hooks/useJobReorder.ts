import { useCallback, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from "react";

import { api } from "../../../lib/api";
import type { Job } from "../../../lib/types";
import { queueStore } from "../../../features/queue";
import { beginDrag, dragTo, moveIndex, rowDrag, type DragState, type RowDrag } from "../utils/reorder";
import { useDragAutoScroll } from "./useDragAutoScroll";
import type { RunCommand } from "./useQueueActions";

const rowSelector = (id: string) => `[data-job-id="${CSS.escape(id)}"]`;
const gripSelector = (id: string) => `[data-grip-id="${CSS.escape(id)}"]`;

export interface JobReorder {
  dragging: boolean;
  dropping: boolean;
  rowDrag: (jobId: string) => RowDrag | null;
  onGripDown: (e: PointerEvent<HTMLButtonElement>, job: Job) => void;
  onGripKey: (e: KeyboardEvent<HTMLButtonElement>, job: Job) => void;
  onPointerMove: (e: PointerEvent<HTMLOListElement>) => void;
  onPointerUp: (e: PointerEvent<HTMLOListElement>) => void;
  onPointerCancel: (e: PointerEvent<HTMLOListElement>) => void;
  onBodyScroll: () => void;
}

export function useJobReorder(
  jobs: Job[],
  bodyRef: RefObject<HTMLElement | null>,
  listRef: RefObject<HTMLOListElement | null>,
  run: RunCommand,
): JobReorder {
  const [drag, setDragState] = useState<DragState | null>(null);
  const [dropping, setDropping] = useState(false);
  const dragRef = useRef<DragState | null>(null);
  const focusGrip = useRef<string | null>(null);
  // Rows are memoized, so their stable callbacks read the latest jobs from here.
  const jobsRef = useRef(jobs);
  useLayoutEffect(() => {
    jobsRef.current = jobs;
  }, [jobs]);

  const setDrag = useCallback((d: DragState | null) => {
    dragRef.current = d;
    setDragState(d);
  }, []);

  useEffect(() => {
    const id = focusGrip.current;
    if (!id) return;
    focusGrip.current = null;
    listRef.current?.querySelector<HTMLButtonElement>(gripSelector(id))?.focus();
  }, [jobs, listRef]);

  const commitMove = useCallback(
    (id: string, order: string[], to: number) => {
      const index = moveIndex(jobsRef.current.map((j) => j.id), id, order, to);
      if (index == null) return;
      queueStore.move(id, index);
      void run(api.moveJob(id, index));
    },
    [run],
  );

  const queuedOrder = () => jobsRef.current.filter((j) => j.status === "queued").map((j) => j.id);

  const onGripDown = useCallback(
    (e: PointerEvent<HTMLButtonElement>, job: Job) => {
      const list = listRef.current;
      if (e.button !== 0 || !list) return;
      const order = queuedOrder();
      const rows = order.map((id) => list.querySelector<HTMLElement>(rowSelector(id)));
      if (rows.some((r) => r === null)) return;
      const rects = rows.map((r) => r!.getBoundingClientRect());
      e.currentTarget.setPointerCapture(e.pointerId);
      e.preventDefault();
      setDrag(beginDrag(job.id, e.pointerId, e.clientY, bodyRef.current?.scrollTop ?? 0, order, rects));
    },
    [bodyRef, listRef, setDrag],
  );

  const updateDrag = useCallback(
    (clientY: number) => {
      const d = dragRef.current;
      if (!d) return;
      const next = dragTo(d, clientY, bodyRef.current?.scrollTop ?? d.scroll0);
      if (next !== d) setDrag(next);
    },
    [bodyRef, setDrag],
  );

  useDragAutoScroll(drag?.id ?? null, dragRef, bodyRef, updateDrag);

  const endDrag = (e: PointerEvent<HTMLOListElement>, commit: boolean) => {
    const d = dragRef.current;
    if (!d || e.pointerId !== d.pointerId) return;
    // Transitions stay off for one frame so rows don't animate from their drag offsets into the new order.
    setDropping(true);
    setDrag(null);
    requestAnimationFrame(() => requestAnimationFrame(() => setDropping(false)));
    if (commit && d.to !== d.from) commitMove(d.id, d.order, d.to);
  };

  const onGripKey = useCallback(
    (e: KeyboardEvent<HTMLButtonElement>, job: Job) => {
      if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
      e.preventDefault();
      const order = queuedOrder();
      const from = order.indexOf(job.id);
      const to = e.key === "ArrowUp" ? from - 1 : from + 1;
      if (from < 0 || to < 0 || to >= order.length) return;
      focusGrip.current = job.id;
      commitMove(job.id, order, to);
    },
    [commitMove],
  );

  return {
    dragging: drag !== null,
    dropping,
    rowDrag: (jobId) => rowDrag(drag, jobId),
    onGripDown,
    onGripKey,
    onPointerMove: (e) => {
      const d = dragRef.current;
      if (d && e.pointerId === d.pointerId) updateDrag(e.clientY);
    },
    onPointerUp: (e) => endDrag(e, true),
    onPointerCancel: (e) => endDrag(e, false),
    onBodyScroll: () => {
      const d = dragRef.current;
      if (d) updateDrag(d.clientY);
    },
  };
}
