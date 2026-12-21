import type { Segment } from "../../../lib/types";
import { findRanges, normalizeForMatch, termsOf, type Range } from "./textMatch";

export interface MatchRef {
  seg: number;
  k: number;
}

export interface Matches {
  map: Map<number, Range[]>;
  flat: MatchRef[];
}

/** A segment matches when it contains every term, in any order, as the backend search decides. */
export function matchSegments(segments: Segment[], query: string): Matches {
  const map = new Map<number, Range[]>();
  const flat: MatchRef[] = [];
  const terms = termsOf(query);
  if (terms.length === 0) return { map, flat };
  segments.forEach((s, i) => {
    const hay = normalizeForMatch(s.text);
    if (!terms.every((t) => hay.includes(t))) return;
    const r = findRanges(s.text, terms, hay);
    if (r.length === 0) return;
    map.set(i, r);
    for (let k = 0; k < r.length; k++) flat.push({ seg: i, k });
  });
  return { map, flat };
}

export function firstMatchFrom(flat: MatchRef[], anchor: number): number {
  const from = Math.max(0, anchor);
  return Math.max(0, flat.findIndex((m) => m.seg >= from));
}

function lastMatchUpTo(flat: MatchRef[], anchor: number): number {
  const from = Math.max(0, anchor);
  for (let k = flat.length - 1; k >= 0; k--) if (flat[k].seg <= from) return k;
  return flat.length - 1;
}

/** The next or previous match; with none selected, the nearest one from the anchor row in that direction. */
export function stepMatch(flat: MatchRef[], current: number, dir: 1 | -1, anchor: number): number {
  if (current >= 0) return (current + dir + flat.length) % flat.length;
  return dir > 0 ? firstMatchFrom(flat, anchor) : lastMatchUpTo(flat, anchor);
}
