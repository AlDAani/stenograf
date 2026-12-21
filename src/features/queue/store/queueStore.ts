import { useSyncExternalStore } from "react";

import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, Job } from "../../../lib/types";
import { isPending } from "./predicates";
import { forgetStagesExcept, trackStage } from "./stages";

export interface QueueSnapshot {
  jobs: Job[];
  running: boolean;
  loaded: boolean;
  error: ErrorInfo | null;
}

let snapshot: QueueSnapshot = { jobs: [], running: false, loaded: false, error: null };
const listeners = new Set<() => void>();
let started = false;

function set(patch: Partial<QueueSnapshot>): void {
  snapshot = { ...snapshot, ...patch };
  for (const l of listeners) l();
}

/** Updates that arrive while the initial list loads are re-applied on top of it. */
let pendingUpdates: Map<string, Job> | null = null;
let listReplacedWhileLoading = false;

function applyJob(job: Job): void {
  trackStage(job);
  if (pendingUpdates) pendingUpdates.set(job.id, job);
  const i = snapshot.jobs.findIndex((j) => j.id === job.id);
  const jobs = snapshot.jobs.slice();
  if (i >= 0) jobs[i] = job;
  else jobs.push(job);
  set({ jobs });
}

function applyList(jobs: Job[]): void {
  jobs.forEach(trackStage);
  if (pendingUpdates) listReplacedWhileLoading = true;
  forgetStagesExcept(jobs);
  set({ jobs, loaded: true, error: null });
}

async function load(): Promise<void> {
  pendingUpdates = new Map();
  listReplacedWhileLoading = false;
  try {
    const [jobs, running] = await Promise.all([api.listJobs(), api.queueRunning()]);
    if (!listReplacedWhileLoading) {
      const merged = jobs.map((j) => pendingUpdates?.get(j.id) ?? j);
      merged.forEach(trackStage);
      set({ jobs: merged, loaded: true, error: null });
    }
    set({ running });
  } catch (e) {
    set({ loaded: true, error: toErrorInfo(e) });
  } finally {
    pendingUpdates = null;
  }
}

async function start(): Promise<void> {
  // Subscribe before loading so nothing emitted during the load is lost.
  await Promise.all([
    api.onJobUpdated(applyJob),
    api.onQueueChanged(applyList),
    api.onQueueRunning((running) => set({ running })),
  ]);
  await load();
}

/** The store subscribes to backend events on first use and stays subscribed, so ETAs keep tracking on other screens. */
function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  if (!started) {
    started = true;
    start().catch((e) => set({ loaded: true, error: toErrorInfo(e) }));
  }
  return () => listeners.delete(listener);
}

const getSnapshot = () => snapshot;

export function useQueue(): QueueSnapshot {
  return useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
}

/** Optimistic local changes, applied before the backend's events confirm them. */
export const queueStore = {
  reload: load,
  /** Jobs returned by add_paths, in case their queue-changed event is late. */
  merge(added: Job[]): void {
    if (added.length === 0) return;
    const known = new Set(snapshot.jobs.map((j) => j.id));
    const fresh = added.filter((j) => !known.has(j.id));
    fresh.forEach(trackStage);
    if (fresh.length) set({ jobs: [...snapshot.jobs, ...fresh] });
  },
  remove(id: string): void {
    set({ jobs: snapshot.jobs.filter((j) => j.id !== id) });
  },
  removeSettled(): void {
    set({ jobs: snapshot.jobs.filter(isPending) });
  },
  /** Mirrors move_job: take the job out, insert it at `index` of the remaining list. */
  move(id: string, index: number): void {
    const jobs = snapshot.jobs.slice();
    const i = jobs.findIndex((j) => j.id === id);
    if (i < 0) return;
    const [job] = jobs.splice(i, 1);
    jobs.splice(Math.max(0, Math.min(jobs.length, index)), 0, job);
    set({ jobs });
  },
  setRunning(running: boolean): void {
    set({ running });
  },
};
