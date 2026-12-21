export interface DownloadProgress {
  received: number;
  total: number | null;
}

export interface FoundUpdate {
  currentVersion: string;
  version: string;
  notes: string | null;
  download: (onProgress: (p: DownloadProgress) => void) => Promise<void>;
  /** On Windows the installer quits the app, so call it only when the queue is idle. */
  install: () => Promise<void>;
  close: () => Promise<void>;
}

export interface Updater {
  check: () => Promise<FoundUpdate | null>;
  relaunch: () => Promise<void>;
}
