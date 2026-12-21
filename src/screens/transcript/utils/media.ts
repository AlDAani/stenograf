const VIDEO_EXT = new Set([
  "mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "mpg", "mpeg", "3gp", "ts", "mts", "m2ts", "ogv",
]);

export const PLAYBACK_RATES = [1, 1.25, 1.5, 1.75, 2, 0.75];
export const SKIP_SECONDS = 5;

export type MediaStatus = "loading" | "ready" | "failed";

export function isVideoPath(path: string): boolean {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  return VIDEO_EXT.has(ext);
}

export function skipBy(media: HTMLMediaElement, seconds: number): void {
  const end = Number.isFinite(media.duration) ? media.duration : Infinity;
  media.currentTime = Math.min(Math.max(0, media.currentTime + seconds), end);
}

export function togglePlayback(media: HTMLMediaElement): void {
  if (media.paused) void media.play().catch(() => {});
  else media.pause();
}
