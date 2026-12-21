import type { Segment } from "../../../lib/types";

export const EMPTY_SEGMENTS: Segment[] = [];

/** Index of the last segment that starts at or before `ms`; -1 before the first. */
export function segmentAt(starts: readonly number[], ms: number): number {
  let lo = 0;
  let hi = starts.length - 1;
  let found = -1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    if (starts[mid] <= ms + 1) {
      found = mid;
      lo = mid + 1;
    } else hi = mid - 1;
  }
  return found;
}

/** Keeps unchanged segment objects so memoized rows skip re-rendering after an edit. */
export function mergeSegments(prev: Segment[], next: Segment[]): Segment[] {
  return next.map((s, i) => {
    const p = prev[i];
    return p && p.startMs === s.startMs && p.endMs === s.endMs && p.text === s.text ? p : s;
  });
}
