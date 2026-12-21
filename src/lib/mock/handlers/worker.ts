import type { Job, JobStatus, Transcript } from "../../types";
import { LECTURE } from "../data/lectures";
import { MODELS } from "../data/models";
import { fakeDuration, timeSegments } from "../data/samples";
import { emit } from "../events";
import { installed, jobs, library, settings } from "../state";
import { hash01, nowSecs } from "../util";
import { summarize } from "./library";

const ACTIVE: JobStatus[] = ["decoding", "transcribing"];
const TICK_MS = 250;

export const isActive = (j: Job) => ACTIVE.includes(j.status);
export const isInFlight = (j: Job) => j.status === "queued" || isActive(j);

let running = true;
let partialCursor = 19;
let partialClock = 0;

export const isRunning = () => running;

export function setRunning(next: boolean): void {
  if (running === next) return;
  running = next;
  emit("queue-running", running);
}

export const jobUpdated = (job: Job) => emit("job-updated", job);
export const queueChanged = () => emit("queue-changed", jobs);

function mockSeconds(job: Job): number {
  const minutes = (job.durationMs ?? 600_000) / 60_000;
  return Math.min(40, Math.max(12, minutes * 0.45));
}

function startNext(): void {
  const job = jobs.find((j) => j.status === "queued");
  if (!job) {
    setRunning(false);
    return;
  }
  const existing = library.find((t) => t.sourcePath === job.sourcePath && t.id !== job.id);
  if (settings.skipUnchanged && existing && existing.sourceSize === job.fileSize && existing.sourceMtime === job.fileMtime) {
    Object.assign(job, { status: "skipped", progress: 1, finishedAt: nowSecs() });
  } else if (!installed.has(job.modelId)) {
    const name = MODELS.find((m) => m.id === job.modelId)?.name ?? job.modelId;
    Object.assign(job, { status: "failed", error: { code: "modelMissing", detail: name }, finishedAt: nowSecs() });
  } else {
    Object.assign(job, { status: "decoding", progress: 0, startedAt: nowSecs(), finishedAt: null, error: null, warning: null, partialText: "" });
  }
  jobUpdated(job);
}

function finishJob(job: Job): void {
  const durationMs = job.durationMs ?? fakeDuration(job.sourcePath);
  const startedAt = job.startedAt ?? nowSecs();
  const finishedAt = nowSecs();
  const count = Math.max(6, Math.min(LECTURE.length, Math.round(durationMs / 50_000)));
  const offset = Math.floor(hash01(job.sourcePath) * (LECTURE.length - count));
  const transcript: Transcript = {
    id: job.id,
    sourcePath: job.sourcePath,
    title: job.title,
    durationMs,
    modelId: job.modelId,
    language: "ru",
    createdAt: finishedAt,
    processingSeconds: Math.max(1, finishedAt - startedAt),
    segments: timeSegments(LECTURE.slice(offset, offset + count), durationMs),
    edited: false,
    sourceSize: job.fileSize,
    sourceMtime: job.fileMtime,
  };
  const existing = library.findIndex((t) => t.id === transcript.id);
  if (existing >= 0) library.splice(existing, 1);
  library.unshift(transcript);

  Object.assign(job, { status: "done", progress: 1, durationMs, finishedAt, partialText: "" });
  jobUpdated(job);
  emit("transcript-ready", summarize(transcript));
}

function advance(job: Job): void {
  if (job.status === "decoding") {
    job.progress = Math.min(1, job.progress + TICK_MS / 2500);
    if (job.progress >= 1) {
      job.status = "transcribing";
      job.progress = 0;
    }
    jobUpdated(job);
    return;
  }
  job.progress = Math.min(1, job.progress + TICK_MS / 1000 / mockSeconds(job));
  partialClock += TICK_MS;
  if (partialClock >= 1200) {
    partialClock = 0;
    const sentence = LECTURE[partialCursor % LECTURE.length];
    partialCursor++;
    job.partialText = `${job.partialText} ${sentence}`.trim().slice(-400);
  }
  if (job.progress >= 1) finishJob(job);
  else jobUpdated(job);
}

function tick(): void {
  const job = jobs.find(isActive);
  if (job) advance(job);
  else if (running) startNext();
}

let timer: ReturnType<typeof setInterval> | null = null;

export function startWorker(): void {
  timer ??= setInterval(tick, TICK_MS);
}
