// The only place the UI talks to the backend. In a plain browser (vite dev
// without Tauri) every call goes to ./mock instead, so screens can be
// developed and screenshotted without the native app.
import type {
  AppInfo,
  DownloadProgress,
  ExportFormat,
  ExportOptions,
  Job,
  ModelState,
  RecordingSnapshot,
  SearchHit,
  Settings,
  Transcript,
  TranscriptSummary,
} from "./types";

export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

type Unlisten = () => void;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(cmd, args);
  }
  const mock = await import("./mock");
  return mock.invoke<T>(cmd, args);
}

async function on<T>(event: string, handler: (payload: T) => void): Promise<Unlisten> {
  if (isTauri) {
    const { listen } = await import("@tauri-apps/api/event");
    return listen<T>(event, (e) => handler(e.payload));
  }
  const mock = await import("./mock");
  return mock.listen<T>(event, handler);
}

export const api = {
  appInfo: () => call<AppInfo>("app_info"),

  getSettings: () => call<Settings>("get_settings"),
  saveSettings: (settings: Settings) => call<Settings>("save_settings", { settings }),

  listModels: () => call<ModelState[]>("list_models"),
  /** Resolves when the download finishes; progress comes via onModelDownload. */
  downloadModel: (id: string) => call<void>("download_model", { id }),
  cancelDownload: (id: string) => call<void>("cancel_download", { id }),
  deleteModel: (id: string) => call<void>("delete_model", { id }),

  listJobs: () => call<Job[]>("list_jobs"),
  addPaths: (paths: string[]) => call<Job[]>("add_paths", { paths }),
  startQueue: () => call<void>("start_queue"),
  pauseQueue: () => call<void>("pause_queue"),
  queueRunning: () => call<boolean>("queue_running"),
  cancelJob: (id: string) => call<void>("cancel_job", { id }),
  retryJob: (id: string) => call<void>("retry_job", { id }),
  removeJob: (id: string) => call<void>("remove_job", { id }),
  clearFinished: () => call<void>("clear_finished"),
  moveJob: (id: string, index: number) => call<void>("move_job", { id, index }),

  listTranscripts: () => call<TranscriptSummary[]>("list_transcripts"),
  getTranscript: (id: string) => call<Transcript>("get_transcript", { id }),
  deleteTranscript: (id: string) => call<void>("delete_transcript", { id }),
  updateSegment: (id: string, index: number, text: string) =>
    call<Transcript>("update_segment", { id, index, text }),
  search: (query: string, limit = 200) => call<SearchHit[]>("search", { query, limit }),

  /** Writes files; `dir` null -> the folder chosen by settings.outputMode (library-only -> the source folder). Returns written paths. */
  exportTranscript: (id: string, formats: ExportFormat[], dir: string | null, options: ExportOptions) =>
    call<string[]>("export_transcript", { id, formats, dir, options }),
  /** Text of one format, e.g. for "Copy all". */
  renderTranscript: (id: string, format: ExportFormat, options: ExportOptions) =>
    call<string>("render_transcript", { id, format, options }),

  startRecording: () => call<RecordingSnapshot>("start_recording"),
  stopRecording: () => call<RecordingSnapshot>("stop_recording"),
  recordingState: () => call<RecordingSnapshot>("recording_state"),

  onJobUpdated: (h: (job: Job) => void) => on<Job>("job-updated", h),
  onQueueChanged: (h: (jobs: Job[]) => void) => on<Job[]>("queue-changed", h),
  onTranscriptReady: (h: (s: TranscriptSummary) => void) => on<TranscriptSummary>("transcript-ready", h),
  onQueueRunning: (h: (running: boolean) => void) => on<boolean>("queue-running", h),
  onModelDownload: (h: (p: DownloadProgress) => void) => on<DownloadProgress>("model-download", h),
  onRecordingState: (h: (s: RecordingSnapshot) => void) => on<RecordingSnapshot>("recording-state", h),
};

/** Native helpers that have no backend command. All are no-ops/fallbacks in the browser mock. */
export const native = {
  async pickFiles(title: string): Promise<string[]> {
    if (!isTauri) return (await import("./mock")).pickFiles();
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ multiple: true, directory: false, title });
    return r == null ? [] : Array.isArray(r) ? r : [r];
  },
  async pickFolder(title: string): Promise<string | null> {
    if (!isTauri) return (await import("./mock")).pickFolder();
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ multiple: false, directory: true, title });
    return typeof r === "string" ? r : null;
  },
  /** URL the <video>/<audio> element can play for a local file. */
  async mediaUrl(path: string): Promise<string> {
    if (!isTauri) return (await import("./mock")).mediaUrl(path);
    const { convertFileSrc } = await import("@tauri-apps/api/core");
    return convertFileSrc(path);
  },
  async reveal(path: string): Promise<void> {
    if (!isTauri) return;
    const { revealItemInDir } = await import("@tauri-apps/plugin-opener");
    await revealItemInDir(path);
  },
  async copyText(text: string): Promise<void> {
    await navigator.clipboard.writeText(text);
  },
  /** Files dropped onto the window. */
  async onDrop(h: (paths: string[]) => void, hover?: (over: boolean) => void): Promise<Unlisten> {
    if (!isTauri) return () => {};
    const { getCurrentWebview } = await import("@tauri-apps/api/webview");
    return getCurrentWebview().onDragDropEvent((e) => {
      const p = e.payload;
      if (p.type === "enter" || p.type === "over") hover?.(true);
      else if (p.type === "leave") hover?.(false);
      else if (p.type === "drop") {
        hover?.(false);
        h(p.paths);
      }
    });
  },
};
