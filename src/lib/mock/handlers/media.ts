import { jobs, library } from "../state";

const cache = new Map<string, string>();

/** Silent 8-bit 4 kHz WAV of the given length, so a player can seek in the browser. */
function silentWav(seconds: number): Blob {
  const rate = 4000;
  const n = Math.max(1, Math.round(seconds * rate));
  const buf = new ArrayBuffer(44 + n);
  const v = new DataView(buf);
  const put = (at: number, s: string) => [...s].forEach((c, i) => v.setUint8(at + i, c.charCodeAt(0)));
  put(0, "RIFF");
  v.setUint32(4, 36 + n, true);
  put(8, "WAVE");
  put(12, "fmt ");
  v.setUint32(16, 16, true);
  v.setUint16(20, 1, true);
  v.setUint16(22, 1, true);
  v.setUint32(24, rate, true);
  v.setUint32(28, rate, true);
  v.setUint16(32, 1, true);
  v.setUint16(34, 8, true);
  put(36, "data");
  v.setUint32(40, n, true);
  new Uint8Array(buf, 44).fill(128);
  return new Blob([buf], { type: "audio/wav" });
}

export async function mediaUrl(path: string): Promise<string> {
  const cached = cache.get(path);
  if (cached) return cached;
  const durationMs =
    library.find((t) => t.sourcePath === path)?.durationMs ?? jobs.find((j) => j.sourcePath === path)?.durationMs ?? 60_000;
  const url = URL.createObjectURL(silentWav(durationMs / 1000));
  cache.set(path, url);
  return url;
}
