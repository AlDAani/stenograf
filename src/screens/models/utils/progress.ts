import type { DownloadProgress } from "../../../lib/types";

export interface ProgressStats {
  total: number;
  ratio: number;
  etaMs: number | null;
  verifying: boolean;
}

export function progressStats(progress: DownloadProgress, fallbackTotal: number): ProgressStats {
  const total = progress.totalBytes > 0 ? progress.totalBytes : fallbackTotal;
  const ratio = total > 0 ? Math.min(1, progress.receivedBytes / total) : 0;
  const left = Math.max(0, total - progress.receivedBytes);
  const etaMs = progress.speedBps > 1 ? Math.max(1000, (left / progress.speedBps) * 1000) : null;
  return { total, ratio, etaMs, verifying: progress.stage === "verifying" };
}
