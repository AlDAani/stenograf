import type { RecordingSnapshot, Transcript } from "../../types";
import { emit } from "../events";
import { library } from "../state";
import { fail, nowSecs, uid, type Command } from "../util";
import { summarize } from "./library";

const idle = (): RecordingSnapshot => ({
  status: "idle",
  startedAt: null,
  me: 0,
  them: 0,
  progress: 0,
  error: null,
});

let snap = idle();
let ticker: ReturnType<typeof setInterval> | null = null;

function set(next: Partial<RecordingSnapshot>) {
  snap = { ...snap, ...next };
  emit("recording-state", snap);
}

function wave(t: number, speed: number, phase: number): number {
  const talk = Math.sin(t / (1700 * speed) + phase) > 0 ? 1 : 0.15;
  return Math.min(1, talk * (0.35 + 0.5 * Math.abs(Math.sin(t / (90 * speed) + phase))));
}

function finish(startedAt: number) {
  const durationMs = Date.now() - startedAt;
  const t: Transcript = {
    id: uid(),
    sourcePath: "/mock/recordings/them.wav",
    title: `Meeting ${new Date(startedAt).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`,
    durationMs,
    modelId: "gigaam-v4",
    language: "ru",
    createdAt: nowSecs(),
    processingSeconds: 1.5,
    edited: false,
    sourceSize: 0,
    sourceMtime: 0,
    segments: [
      { startMs: 0, endMs: 2400, text: "Всем привет, начинаем созвон.", speaker: "me" },
      { startMs: 2600, endMs: 5200, text: "Привет! Да, я готов.", speaker: "them:1" },
      { startMs: 5300, endMs: 7900, text: "И я тут, слышно хорошо.", speaker: "them:2" },
      { startMs: 8100, endMs: 9900, text: "Тогда по первому пункту.", speaker: "me" },
      { startMs: 10000, endMs: 12000, text: "Давай.", speaker: "me" },
    ],
  };
  library.push(t);
  set(idle());
  emit("transcript-ready", summarize(t));
}

export const recordingCommands: Record<string, Command> = {
  recording_state: () => snap,
  start_recording: () => {
    if (snap.status === "recording" || snap.status === "processing") throw fail("other", "busy");
    set({ ...idle(), status: "recording", startedAt: Date.now() });
    ticker = setInterval(() => {
      const t = Date.now();
      set({ me: wave(t, 1, 0), them: wave(t, 1.3, 2) });
    }, 100);
    return snap;
  },
  stop_recording: () => {
    if (snap.status !== "recording" || snap.startedAt == null) throw fail("other", "idle");
    if (ticker) clearInterval(ticker);
    ticker = null;
    const startedAt = snap.startedAt;
    set({ status: "processing", me: 0, them: 0, progress: 0 });
    let p = 0;
    const step = setInterval(() => {
      p += 0.2;
      if (p < 1) return set({ progress: p });
      clearInterval(step);
      finish(startedAt);
    }, 300);
    return snap;
  },
};
