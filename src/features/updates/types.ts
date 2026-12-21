export type UpdateStatus = "idle" | "checking" | "available" | "downloading" | "ready" | "upToDate" | "error";

export interface UpdateError {
  kind: "check" | "install";
  detail: string | null;
}

export interface UpdateState {
  status: UpdateStatus;
  currentVersion: string | null;
  version: string | null;
  notes: string | null;
  /** 0..1, or null while the size is unknown. */
  progress: number | null;
  error: UpdateError | null;
  waitingForQueue: boolean;
}

export interface UpdatesContextValue extends UpdateState {
  check: () => Promise<void>;
  install: () => void;
}
