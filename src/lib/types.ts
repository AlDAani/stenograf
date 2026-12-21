// Mirrors src-tauri/src/core/types.rs exactly (camelCase over IPC).

export type Ms = number;

export interface Segment {
  startMs: Ms;
  endMs: Ms;
  text: string;
  /** "me", "them" or "them:N" in meeting recordings. */
  speaker?: string;
}

export interface Transcript {
  id: string;
  sourcePath: string;
  title: string;
  durationMs: Ms;
  modelId: string;
  language: string;
  createdAt: number;
  processingSeconds: number;
  segments: Segment[];
  edited: boolean;
  sourceSize: number;
  sourceMtime: number;
}

export interface TranscriptSummary {
  id: string;
  sourcePath: string;
  title: string;
  durationMs: Ms;
  modelId: string;
  language: string;
  createdAt: number;
  wordCount: number;
  preview: string;
}

export interface SearchHit {
  transcriptId: string;
  title: string;
  segmentIndex: number;
  startMs: Ms;
  text: string;
}

export type JobStatus =
  | "queued"
  | "decoding"
  | "transcribing"
  | "done"
  | "failed"
  | "canceled"
  | "skipped";

export type ErrorCode =
  | "io"
  | "decode"
  | "unsupportedAudio"
  | "noAudioTrack"
  | "sourceMissing"
  | "modelMissing"
  | "engine"
  | "download"
  | "checksum"
  | "canceled"
  | "notFound"
  | "export"
  | "other";

/** Every backend error crosses IPC as this shape; the UI translates `code`. */
export interface ErrorInfo {
  code: ErrorCode;
  detail: string | null;
}

export interface Job {
  id: string;
  sourcePath: string;
  title: string;
  status: JobStatus;
  progress: number;
  durationMs: Ms | null;
  modelId: string;
  error: ErrorInfo | null;
  warning: ErrorInfo | null;
  addedAt: number;
  startedAt: number | null;
  finishedAt: number | null;
  fileSize: number;
  fileMtime: number;
  partialText: string;
}

export type OutputMode = "nextToSource" | "folder" | "libraryOnly";
export type ExportFormat = "txt" | "md" | "srt" | "vtt" | "docx" | "json";

export interface Replacement {
  from: string;
  to: string;
  wholeWord: boolean;
  caseSensitive: boolean;
}

export type UiLanguage = "system" | "ru" | "en";

export interface Settings {
  modelId: string;
  language: string;
  uiLanguage: UiLanguage;
  outputMode: OutputMode;
  outputDir: string | null;
  autoExport: ExportFormat[];
  timestampsInText: boolean;
  removeFillers: boolean;
  replacements: Replacement[];
  skipUnchanged: boolean;
  autoStart: boolean;
  autoUpdate: boolean;
  theme: "system" | "light" | "dark";
}

export interface ModelInfo {
  id: string;
  name: string;
  languages: string[];
  fileName: string;
  url: string;
  sha256: string;
  sizeBytes: number;
  recommended: boolean;
}

export interface DownloadProgress {
  modelId: string;
  receivedBytes: number;
  totalBytes: number;
  speedBps: number;
  stage: "downloading" | "verifying" | "done" | "failed" | "canceled";
  error: ErrorInfo | null;
}

export interface ModelState {
  info: ModelInfo;
  installed: boolean;
  downloading: DownloadProgress | null;
}

export interface AppInfo {
  version: string;
  dataDir: string;
  /** "Metal", "Vulkan", "CPU" ... as reported by the engine build. */
  backend: string;
  os: "macos" | "windows" | "linux";
}

export interface ExportOptions {
  timestampsInText: boolean;
  removeFillers: boolean;
}

export type RecordingStatus = "idle" | "recording" | "processing" | "error";

export interface RecordingSnapshot {
  status: RecordingStatus;
  /** Unix milliseconds. */
  startedAt: number | null;
  me: number;
  them: number;
  progress: number;
  error: ErrorInfo | null;
}
