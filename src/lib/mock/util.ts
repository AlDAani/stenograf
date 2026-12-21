import { baseName } from "../format";
import type { ErrorCode, ErrorInfo } from "../types";

export type Args = Record<string, unknown>;
export type Command = (args: Args) => unknown;

export const nowSecs = () => Math.floor(Date.now() / 1000);
export const clone = <T>(v: T): T => structuredClone(v);
export const delay = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
export const str = (v: unknown): string => (typeof v === "string" ? v : String(v ?? ""));

/** Rejections carry ErrorInfo, like AppError over Tauri IPC. */
export function fail(code: ErrorCode, detail: string | null = null): ErrorInfo {
  return { code, detail };
}

export function uid(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) return crypto.randomUUID();
  return Math.random().toString(36).slice(2) + Date.now().toString(36);
}

export function stem(path: string): string {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(0, dot) : name;
}

export function extOf(path: string): string {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
}

const MEDIA_EXTENSIONS = new Set([
  "mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "mpg", "mpeg", "ts", "mts", "m2ts", "3gp",
  "mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus", "wma", "aiff", "aif", "caf", "amr",
]);

export const isMedia = (path: string) => MEDIA_EXTENSIONS.has(extOf(path));

/** Stable value in [0, 1) per string, so a path always gets the same fake duration. */
export function hash01(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return ((h >>> 0) % 10_000) / 10_000;
}

/** Case-insensitive, ё equals е. */
export const norm = (s: string) => s.toLowerCase().replace(/ё/g, "е");

export const natural = new Intl.Collator("ru", { numeric: true, sensitivity: "base" });
