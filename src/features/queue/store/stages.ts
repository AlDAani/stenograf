import type { Job, JobStatus } from "../../../lib/types";
import { isActive } from "./predicates";

interface StageMark {
  status: JobStatus;
  t0: number;
  /** Progress when the stage was first seen: it may already have been under way. */
  p0: number;
}

const stages = new Map<string, StageMark>();

export function trackStage(job: Job): void {
  const mark = stages.get(job.id);
  const restarted = mark && mark.status === job.status && job.progress < mark.p0;
  if (!mark || mark.status !== job.status || restarted) {
    stages.set(job.id, { status: job.status, t0: performance.now(), p0: job.progress });
  }
}

export function forgetStagesExcept(jobs: Job[]): void {
  const ids = new Set(jobs.map((j) => j.id));
  for (const id of stages.keys()) if (!ids.has(id)) stages.delete(id);
}

/** Milliseconds left in the job's current stage at the speed seen this session; null until there is enough signal. */
export function stageEtaMs(job: Job): number | null {
  if (!isActive(job)) return null;
  const mark = stages.get(job.id);
  if (!mark || mark.status !== job.status) return null;
  const elapsed = performance.now() - mark.t0;
  const done = job.progress - mark.p0;
  if (elapsed < 1500 || done < 0.01) return null;
  return (elapsed / done) * Math.max(0, 1 - job.progress);
}
