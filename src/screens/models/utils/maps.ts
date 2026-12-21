import type { DownloadProgress, ErrorInfo, ModelState } from "../../../lib/types";

export type ProgressMap = Record<string, DownloadProgress>;
export type ErrorMap = Record<string, ErrorInfo>;

export function without<T>(map: Record<string, T>, id: string): Record<string, T> {
  if (!(id in map)) return map;
  const next = { ...map };
  delete next[id];
  return next;
}

/** Keeps bars for downloads that are running, including ones this screen is still awaiting. */
export function syncProgress(prev: ProgressMap, list: ModelState[], inFlight: ReadonlySet<string>): ProgressMap {
  const next: ProgressMap = {};
  for (const m of list) {
    const id = m.info.id;
    if (m.downloading) next[id] = prev[id] ?? m.downloading;
    else if (inFlight.has(id) && prev[id]) next[id] = prev[id];
  }
  return next;
}

export function startingProgress(id: string, totalBytes: number): DownloadProgress {
  return { modelId: id, receivedBytes: 0, totalBytes, speedBps: 0, stage: "downloading", error: null };
}
