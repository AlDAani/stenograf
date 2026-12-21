import type { Job } from "../../../lib/types";
import { isPending } from "./predicates";
import { stageEtaMs } from "./stages";

const DECODE_SHARE = 0.1;
/** Processing seconds per media second before any job has finished (GigaAM on a GPU). */
const DEFAULT_RTF = 0.05;
const DEFAULT_DURATION_MS = 20 * 60_000;

/** Median processing time per media time over finished jobs, else a default. */
export function realTimeFactor(jobs: Job[]): number {
  const samples = jobs
    .filter((j) => j.status === "done" && j.durationMs && j.durationMs >= 30_000 && j.startedAt && j.finishedAt && j.finishedAt > j.startedAt)
    .map((j) => ((j.finishedAt! - j.startedAt!) * 1000) / j.durationMs!)
    .sort((a, b) => a - b);
  if (samples.length === 0) return DEFAULT_RTF;
  const mid = samples[Math.floor(samples.length / 2)];
  return Math.min(2, Math.max(0.002, mid));
}

export function queueEtaMs(jobs: Job[]): number | null {
  const pending = jobs.filter(isPending);
  if (pending.length === 0) return null;
  const rtf = realTimeFactor(jobs);
  const known = jobs.map((j) => j.durationMs).filter((d): d is number => d != null && d > 0);
  const avg = known.length ? known.reduce((a, b) => a + b, 0) / known.length : DEFAULT_DURATION_MS;

  let total = 0;
  for (const job of pending) {
    const work = (job.durationMs ?? avg) * rtf;
    if (job.status === "queued") total += work;
    else if (job.status === "decoding") total += (stageEtaMs(job) ?? work * DECODE_SHARE * (1 - job.progress)) + work * (1 - DECODE_SHARE);
    else total += stageEtaMs(job) ?? work * (1 - DECODE_SHARE) * (1 - job.progress);
  }
  return total;
}
