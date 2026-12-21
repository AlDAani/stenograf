import { baseName } from "../../format";
import type { Job, JobStatus, Segment, Transcript } from "../../types";
import { hash01, nowSecs, uid } from "../util";
import { LECTURE, UNIT_LECTURE } from "./lectures";
import { INTERVIEW, STANDUP, VOICE_NOTE, WEBINAR } from "./recordings";

export const HOME = "/Users/demo";
export const COURSE = `${HOME}/Видео/Курс по тестированию`;
export const DOWNLOADS = `${HOME}/Загрузки`;

const ID_UNIT_LECTURE = "t-lecture-03";

/** Spreads `texts` over `durationMs` in proportion to their length, with short pauses between them. */
export function timeSegments(texts: string[], durationMs: number): Segment[] {
  const pauses = texts.map((_, i) => 500 + ((i * 7) % 5) * 300);
  const pauseTotal = pauses.reduce((a, b) => a + b, 0);
  const lengths = texts.map((t) => t.length);
  const lenTotal = lengths.reduce((a, b) => a + b, 0) || 1;
  const speech = Math.max(durationMs - pauseTotal - 1500, texts.length * 1000);
  const out: Segment[] = [];
  let t = 1500;
  texts.forEach((text, i) => {
    const len = Math.round((speech * lengths[i]) / lenTotal);
    out.push({ startMs: t, endMs: t + len, text });
    t += len + pauses[i];
  });
  return out;
}

/** 3 to 60 minutes, stable per path. */
export function fakeDuration(path: string): number {
  const minutes = 3 + hash01(path) * 57;
  return Math.round(minutes * 60_000 + hash01(path + "s") * 59_000);
}

interface SampleSpec {
  id: string;
  path: string;
  durationMs: number;
  texts: string[];
  daysAgo: number;
  modelId?: string;
  edited?: boolean;
}

function makeTranscript(spec: SampleSpec): Transcript {
  const created = nowSecs() - Math.round(spec.daysAgo * 86_400);
  return {
    id: spec.id,
    sourcePath: spec.path,
    title: baseName(spec.path),
    durationMs: spec.durationMs,
    modelId: spec.modelId ?? "gigaam-v4",
    language: "ru",
    createdAt: created,
    processingSeconds: Math.round((spec.durationMs / 1000) * 0.045),
    segments: timeSegments(spec.texts, spec.durationMs),
    edited: spec.edited ?? false,
    sourceSize: Math.round(spec.durationMs * 95),
    sourceMtime: created - 3600,
  };
}

export function makeJob(path: string, status: JobStatus, modelId: string, extra: Partial<Job> = {}): Job {
  const durationMs = extra.durationMs !== undefined ? extra.durationMs : fakeDuration(path);
  return {
    id: uid(),
    sourcePath: path,
    title: baseName(path),
    status,
    progress: 0,
    durationMs,
    modelId,
    error: null,
    warning: null,
    addedAt: nowSecs() - 600,
    startedAt: null,
    finishedAt: null,
    fileSize: Math.round((durationMs ?? 600_000) * 95),
    fileMtime: nowSecs() - 86_400,
    partialText: "",
    ...extra,
  };
}

export function sampleLibrary(): Transcript[] {
  return [
    makeTranscript({ id: "t-lecture-04", path: `${COURSE}/Лекция 04 — Пирамида тестирования.mp4`, durationMs: 2_412_000, texts: LECTURE, daysAgo: 0.08 }),
    makeTranscript({ id: "t-standup", path: `${HOME}/Записи/Созвон с командой 12.12.m4a`, durationMs: 1_083_000, texts: STANDUP, daysAgo: 1.2, edited: true }),
    makeTranscript({ id: ID_UNIT_LECTURE, path: `${COURSE}/Лекция 03 — Юнит-тесты и моки.mp4`, durationMs: 2_655_000, texts: UNIT_LECTURE, daysAgo: 2.4 }),
    makeTranscript({ id: "t-interview", path: `${HOME}/Записи/Интервью — Анна, QA-лид.mp3`, durationMs: 1_634_000, texts: INTERVIEW, daysAgo: 6 }),
    makeTranscript({ id: "t-webinar", path: `${DOWNLOADS}/Вебинар — Playwright на практике.mp4`, durationMs: 3_126_000, texts: WEBINAR, daysAgo: 14, modelId: "whisper-large-v3-turbo" }),
    makeTranscript({ id: "t-voice", path: `${HOME}/Записи/Голосовая заметка 3.m4a`, durationMs: 97_000, texts: VOICE_NOTE, daysAgo: 40 }),
  ];
}

export function sampleJobs(modelId: string): Job[] {
  const doneStarted = nowSecs() - 2 * 3600;
  return [
    makeJob(`${COURSE}/Лекция 03 — Юнит-тесты и моки.mp4`, "done", modelId, {
      id: ID_UNIT_LECTURE,
      progress: 1,
      durationMs: 2_655_000,
      startedAt: doneStarted,
      finishedAt: doneStarted + 124,
    }),
    makeJob(`${HOME}/Видео/Запись экрана 2026-12-18 в 14.02.mov`, "failed", modelId, {
      durationMs: 412_000,
      startedAt: doneStarted + 125,
      finishedAt: doneStarted + 126,
      error: { code: "noAudioTrack", detail: null },
    }),
    makeJob(`${COURSE}/Лекция 05 — Интеграционные тесты.mp4`, "transcribing", modelId, {
      progress: 0.34,
      durationMs: 2_771_000,
      startedAt: nowSecs() - 40,
      partialText: LECTURE.slice(16, 19).join(" ").slice(-400),
    }),
    makeJob(`${COURSE}/Лекция 06 — E2E и Playwright.mp4`, "queued", modelId, { durationMs: 3_065_000 }),
    makeJob(`${COURSE}/Лекция 07 — Моки, стабы и фейки.mkv`, "queued", modelId, { durationMs: 2_318_000 }),
    makeJob(`${COURSE}/Разбор домашнего задания 2.m4a`, "queued", modelId, { durationMs: 1_388_000 }),
  ];
}
