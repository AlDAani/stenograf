/** [start, end) in UTF-16 code units of the original text. */
export type Range = [number, number];

/** Mirrors the backend search: lower case, "ё" folded to "е", one UTF-16 unit per unit so indices map back. */
export function normalizeForMatch(s: string): string {
  let out = "";
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    let l = c.toLowerCase();
    // "İ" lower-cases to two units, which would shift every later index.
    if (l.length !== 1) l = c;
    out += l === "ё" ? "е" : l;
  }
  return out;
}

export function termsOf(query: string): string[] {
  return normalizeForMatch(query)
    .split(/\s+/)
    .filter((t) => t.length > 0);
}

export function findRanges(text: string, terms: string[], normalized?: string): Range[] {
  if (terms.length === 0 || text.length === 0) return [];
  const hay = normalized ?? normalizeForMatch(text);
  const found: Range[] = [];
  for (const term of terms) {
    let from = 0;
    for (;;) {
      const i = hay.indexOf(term, from);
      if (i < 0) break;
      found.push([i, i + term.length]);
      from = i + term.length;
    }
  }
  if (found.length < 2) return found;
  found.sort((a, b) => a[0] - b[0]);
  const merged: Range[] = [found[0]];
  for (let k = 1; k < found.length; k++) {
    const last = merged[merged.length - 1];
    const cur = found[k];
    if (cur[0] <= last[1]) last[1] = Math.max(last[1], cur[1]);
    else merged.push(cur);
  }
  return merged;
}

/** A window of `max` characters around the first match, on word boundaries when one is near. */
export function snippet(text: string, ranges: Range[], max = 220): { text: string; ranges: Range[] } {
  if (text.length <= max) return { text, ranges };
  const first = ranges.length > 0 ? ranges[0][0] : 0;
  let start = Math.max(0, first - Math.floor(max / 3));
  if (start > 0) {
    const space = text.lastIndexOf(" ", start);
    if (space >= 0 && start - space < 20) start = space + 1;
  }
  let end = Math.min(text.length, start + max);
  if (end < text.length) {
    const space = text.indexOf(" ", end);
    if (space >= 0 && space - end < 20) end = space;
  }
  const prefix = start > 0 ? "…" : "";
  const suffix = end < text.length ? "…" : "";
  const shift = prefix.length - start;
  const inside = ranges
    .filter(([a, b]) => a < end && b > start)
    .map(([a, b]): Range => [Math.max(a, start) + shift, Math.min(b, end) + shift]);
  return { text: prefix + text.slice(start, end) + suffix, ranges: inside };
}

/** Counted the way the backend counts: whitespace-separated. */
export function countWords(texts: readonly string[]): number {
  let n = 0;
  for (const t of texts) {
    const trimmed = t.trim();
    if (trimmed) n += trimmed.split(/\s+/).length;
  }
  return n;
}
