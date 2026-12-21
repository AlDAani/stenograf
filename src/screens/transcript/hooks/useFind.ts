import { useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import type { Segment } from "../../../lib/types";
import { clearPendingFind, peekPendingFind } from "../utils/handoff";
import { firstMatchFrom, matchSegments, stepMatch, type MatchRef } from "../utils/findMatches";
import type { ListScroll } from "./useListScroll";

/**
 * In-transcript find. Matches the way the library search does, so a query
 * handed over from a library hit always finds the segment it opened on.
 */
export function useFind(id: string, segments: Segment[], anchorIndex: number, scroll: ListScroll) {
  const [query, setQuery] = useState(() => peekPendingFind(id));
  const [current, setCurrent] = useState(-1);
  const deferred = useDeferredValue(query);
  const matches = useMemo(() => matchSegments(segments, deferred), [segments, deferred]);
  const anchorRef = useRef(anchorIndex);
  anchorRef.current = anchorIndex;

  useEffect(() => {
    clearPendingFind();
  }, []);

  const show = useCallback(
    (n: number, seg: number) => {
      setCurrent(n);
      scroll.markUserScroll();
      requestAnimationFrame(() => scroll.scrollTo(seg, { smooth: true, center: true }));
    },
    [scroll],
  );

  // A new query jumps to the first match at or after the current place, like a
  // browser's find; a query handed over from the library does not, the seek
  // position wins there. Edits to the text keep the current match.
  const lastQuery = useRef(peekPendingFind(id) ? deferred : null);
  useEffect(() => {
    const flat = matches.flat;
    if (lastQuery.current === deferred) {
      setCurrent((c) => (c >= flat.length ? flat.length - 1 : c));
      return;
    }
    lastQuery.current = deferred;
    if (flat.length === 0) {
      setCurrent(-1);
      return;
    }
    const n = firstMatchFrom(flat, anchorRef.current);
    show(n, flat[n].seg);
  }, [matches, deferred, show]);

  const go = useCallback(
    (dir: 1 | -1) => {
      const flat = matches.flat;
      if (flat.length === 0) return;
      const n = stepMatch(flat, current, dir, anchorRef.current);
      show(n, flat[n].seg);
    },
    [matches, current, show],
  );

  const currentMatch = useMemo<MatchRef | null>(
    () => (current >= 0 ? matches.flat[current] ?? null : null),
    [matches, current],
  );

  return {
    query,
    setQuery,
    active: deferred.trim().length > 0,
    matchMap: matches.map,
    count: matches.flat.length,
    current,
    currentMatch,
    go,
  };
}
