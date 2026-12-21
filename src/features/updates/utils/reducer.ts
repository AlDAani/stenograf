import type { DownloadProgress } from "../bridge/types";
import type { UpdateState } from "../types";

export type UpdateAction =
  | { type: "checkStarted" }
  | { type: "found"; currentVersion: string; version: string; notes: string | null }
  | { type: "none" }
  | { type: "checkFailed"; detail: string | null }
  | { type: "waitForQueue" }
  | { type: "installStarted" }
  | { type: "progress"; progress: DownloadProgress }
  | { type: "installed" }
  | { type: "installFailed"; detail: string | null }
  | { type: "relaunched" };

export const initialUpdateState: UpdateState = {
  status: "idle",
  currentVersion: null,
  version: null,
  notes: null,
  progress: null,
  error: null,
  waitingForQueue: false,
};

export function updateReducer(state: UpdateState, action: UpdateAction): UpdateState {
  switch (action.type) {
    case "checkStarted":
      return { ...state, status: "checking", error: null };
    case "found":
      return {
        ...state,
        status: "available",
        currentVersion: action.currentVersion,
        version: action.version,
        notes: action.notes,
        error: null,
      };
    case "none":
      return { ...state, status: "upToDate", version: null, notes: null, error: null, waitingForQueue: false };
    case "checkFailed":
      return { ...state, status: "error", error: { kind: "check", detail: action.detail } };
    case "waitForQueue":
      return {
        ...state,
        status: state.status === "downloading" ? "available" : state.status,
        progress: null,
        waitingForQueue: true,
      };
    case "installStarted":
      return { ...state, status: "downloading", progress: null, error: null, waitingForQueue: false };
    case "progress": {
      const { received, total } = action.progress;
      return { ...state, progress: total ? Math.min(1, received / total) : null };
    }
    case "installed":
      return { ...state, status: "ready", progress: 1, waitingForQueue: false };
    case "installFailed":
      return {
        ...state,
        status: "error",
        progress: null,
        waitingForQueue: false,
        error: { kind: "install", detail: action.detail },
      };
    case "relaunched":
      return { ...initialUpdateState, status: "upToDate", currentVersion: state.version };
  }
}
