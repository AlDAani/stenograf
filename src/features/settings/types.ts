import type { ErrorInfo, Settings } from "../../lib/types";

export type SaveState =
  | { kind: "idle" }
  | { kind: "saving" }
  | { kind: "saved" }
  | { kind: "error"; error: ErrorInfo };

export interface SettingsContextValue {
  settings: Settings | null;
  loadError: ErrorInfo | null;
  saveState: SaveState;
  update: (patch: Partial<Settings>) => void;
  reload: () => void;
  retrySave: () => void;
}
