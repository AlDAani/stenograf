/**
 * Pointer drag of a queued row. Rects are measured once at the start in
 * viewport coordinates; later scrolling of the list is added to the pointer
 * offset (`scroll0`), so those start positions stay valid.
 */
export interface DragState {
  id: string;
  pointerId: number;
  startY: number;
  /** Latest pointer position, to re-evaluate the drag on scroll. */
  clientY: number;
  scroll0: number;
  /** Offset of the dragged row in list content pixels. */
  dy: number;
  /** Bounds for `dy`: the row's center stays between the first and last queued row. */
  minDy: number;
  maxDy: number;
  order: string[];
  from: number;
  /** Insertion index among the other queued rows. */
  to: number;
  centers: number[];
  /** Distance between neighbouring rows, gap included. */
  step: number;
  rowTop: number;
  rowHeight: number;
}

export interface RowDrag {
  offset: number;
  lifted: boolean;
}

const AUTOSCROLL_EDGE = 56;
const AUTOSCROLL_SPEED = 900;

export function beginDrag(id: string, pointerId: number, clientY: number, scrollTop: number, order: string[], rects: DOMRect[]): DragState {
  const from = order.indexOf(id);
  const own = rects[from];
  const step = rects.length > 1 ? Math.abs(rects[1].top - rects[0].top) : own.height;
  const centers = rects.map((r) => r.top + r.height / 2);
  return {
    id,
    pointerId,
    startY: clientY,
    clientY,
    scroll0: scrollTop,
    dy: 0,
    minDy: centers[0] - centers[from],
    maxDy: centers[centers.length - 1] - centers[from],
    order,
    from,
    to: from,
    centers,
    step,
    rowTop: own.top,
    rowHeight: own.height,
  };
}

/** The drag for a pointer at `clientY` and the list's current scroll, or the same object when nothing changed. */
export function dragTo(d: DragState, clientY: number, scrollTop: number): DragState {
  const dy = Math.max(d.minDy, Math.min(d.maxDy, clientY - d.startY + scrollTop - d.scroll0));
  const center = d.rowTop + d.rowHeight / 2 + dy;
  const to = d.centers.filter((c, i) => i !== d.from && c < center).length;
  if (dy === d.dy && to === d.to && clientY === d.clientY) return d;
  return { ...d, clientY, dy, to };
}

export function rowDrag(d: DragState | null, jobId: string): RowDrag | null {
  if (!d) return null;
  if (jobId === d.id) return { offset: d.dy, lifted: true };
  const k = d.order.indexOf(jobId);
  if (k < 0) return null;
  const before = k < d.from ? k : k - 1;
  const after = before < d.to ? before : before + 1;
  return { offset: (after - k) * d.step, lifted: false };
}

/**
 * Index for move_job that puts `id` before the queued row at `to` among the
 * other queued rows, counted in the full list without `id`; null when there is nowhere to go.
 */
export function moveIndex(allIds: string[], id: string, order: string[], to: number): number | null {
  const others = order.filter((x) => x !== id);
  if (others.length === 0) return null;
  const rest = allIds.filter((x) => x !== id);
  const index = to < others.length ? rest.indexOf(others[to]) : rest.indexOf(others[others.length - 1]) + 1;
  return index < 0 ? null : index;
}

/** Scroll speed in px/s for a pointer near the list's top or bottom edge; negative scrolls up. */
export function autoScrollSpeed(clientY: number, top: number, bottom: number): number {
  let v = 0;
  if (clientY < top + AUTOSCROLL_EDGE) v = -(top + AUTOSCROLL_EDGE - clientY) / AUTOSCROLL_EDGE;
  else if (clientY > bottom - AUTOSCROLL_EDGE) v = (clientY - (bottom - AUTOSCROLL_EDGE)) / AUTOSCROLL_EDGE;
  return Math.max(-1, Math.min(1, v)) * AUTOSCROLL_SPEED;
}
