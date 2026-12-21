import type { Job } from "../../types";
import { COURSE, DOWNLOADS, HOME, makeJob } from "../data/samples";
import { jobs, settings } from "../state";
import { delay, extOf, fail, hash01, isMedia, natural, nowSecs, str, type Command } from "../util";
import { isInFlight, isRunning, jobUpdated, queueChanged, setRunning } from "./worker";

function findJob(id: unknown): Job {
  const job = jobs.find((j) => j.id === id);
  if (!job) throw fail("notFound", str(id));
  return job;
}

/** Folders, which have no extension here, expand to a few lessons each. */
function expand(paths: string[]): string[] {
  const files: string[] = [];
  for (const p of paths) {
    if (isMedia(p)) files.push(p);
    else if (!extOf(p)) {
      const n = 3 + Math.floor(hash01(p) * 4);
      for (let i = 1; i <= n; i++) files.push(`${p}/Урок ${i}.mp4`);
    }
  }
  return files.sort((a, b) => natural.compare(a, b));
}

function addPaths(paths: string[]): Job[] {
  const busy = new Set(jobs.filter(isInFlight).map((j) => j.sourcePath));
  const added: Job[] = [];
  for (const path of expand(paths)) {
    if (busy.has(path)) continue;
    busy.add(path);
    const job = makeJob(path, "queued", settings.modelId, { addedAt: nowSecs() });
    jobs.push(job);
    added.push(job);
  }
  if (added.length > 0) {
    queueChanged();
    if (settings.autoStart) setRunning(true);
  }
  return added;
}

export const queueCommands: Record<string, Command> = {
  list_jobs: () => jobs,
  add_paths: (a) => addPaths((a.paths as string[]) ?? []),
  start_queue: () => setRunning(jobs.some(isInFlight)),
  pause_queue: () => setRunning(false),
  queue_running: () => isRunning(),
  cancel_job: (a) => {
    const job = findJob(a.id);
    if (!isInFlight(job)) return;
    Object.assign(job, { status: "canceled", partialText: "", finishedAt: nowSecs() });
    jobUpdated(job);
  },
  retry_job: (a) => {
    const job = findJob(a.id);
    if (isInFlight(job)) return;
    Object.assign(job, { status: "queued", progress: 0, error: null, warning: null, partialText: "", startedAt: null, finishedAt: null });
    jobUpdated(job);
    if (settings.autoStart) setRunning(true);
  },
  remove_job: (a) => {
    const i = jobs.findIndex((j) => j.id === a.id);
    if (i < 0) return;
    jobs.splice(i, 1);
    queueChanged();
  },
  clear_finished: () => {
    const keep = jobs.filter(isInFlight);
    if (keep.length === jobs.length) return;
    jobs.splice(0, jobs.length, ...keep);
    queueChanged();
  },
  move_job: (a) => {
    const i = jobs.findIndex((j) => j.id === a.id);
    if (i < 0) throw fail("notFound", str(a.id));
    const [job] = jobs.splice(i, 1);
    jobs.splice(Math.max(0, Math.min(jobs.length, Number(a.index) || 0)), 0, job);
    queueChanged();
  },
};

let pickCounter = 8;

export async function pickFiles(): Promise<string[]> {
  await delay(150);
  const a = pickCounter++;
  const b = pickCounter++;
  return [`${COURSE}/Лекция ${String(a).padStart(2, "0")} — Нагрузочное тестирование.mp4`, `${HOME}/Записи/Встреча ${b}.m4a`];
}

export async function pickFolder(): Promise<string | null> {
  await delay(150);
  return `${HOME}/Видео/Вебинары ${pickCounter++}`;
}

/** Files dropped in a browser have no path; they are placed in a fake Downloads folder. */
export function droppedPaths(names: string[]): string[] {
  return names.map((name) => `${DOWNLOADS}/${name}`);
}
