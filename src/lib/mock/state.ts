import type { DownloadProgress, Job, Settings, Transcript } from "../types";
import { defaultSettings } from "./data/settings";
import { sampleJobs, sampleLibrary } from "./data/samples";

export interface ActiveDownload {
  progress: DownloadProgress;
  cancel: () => void;
}

export const settings: Settings = defaultSettings();
export const library: Transcript[] = sampleLibrary();
export const jobs: Job[] = sampleJobs(settings.modelId);
export const installed = new Set<string>(["gigaam-v4"]);
export const downloads = new Map<string, ActiveDownload>();
