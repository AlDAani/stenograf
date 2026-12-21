import { baseName, dirName } from "../../../lib/format";

const AUDIO_EXT = new Set(["mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus", "wma", "aiff", "aif", "caf", "amr"]);

export const SUPPORTED_FORMATS = "MP4 · MOV · MKV · WEBM · MP3 · M4A · WAV · FLAC";

export function isAudio(path: string): boolean {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  return dot > 0 && AUDIO_EXT.has(name.slice(dot + 1).toLowerCase());
}

/** The folder with the home directory shortened to "~" (macOS, Linux and Windows paths). */
export function shortFolder(path: string): string {
  return dirName(path).replace(/^(\/Users\/[^/]+|\/home\/[^/]+|[A-Za-z]:\\Users\\[^\\]+)(?=$|[\\/])/, "~");
}
