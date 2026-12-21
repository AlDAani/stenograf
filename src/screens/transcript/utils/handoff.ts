// Navigation state between the library and a transcript, kept for the app session only.

let lastLibraryQuery = "";
let pendingFind: { id: string; query: string } | null = null;

export function getLastLibraryQuery(): string {
  return lastLibraryQuery;
}

export function setLastLibraryQuery(q: string): void {
  lastLibraryQuery = q;
}

/** A transcript opened from a search hit starts with that query in its find field. */
export function setPendingFind(id: string, query: string): void {
  pendingFind = query ? { id, query } : null;
}

/** Reads without consuming, so it is safe in render and under StrictMode; clear it in an effect. */
export function peekPendingFind(id: string): string {
  return pendingFind && pendingFind.id === id ? pendingFind.query : "";
}

export function clearPendingFind(): void {
  pendingFind = null;
}
