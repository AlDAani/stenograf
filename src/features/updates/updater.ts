import { isTauri } from "../../lib/api";
import type { Updater } from "./bridge/types";

async function load(): Promise<Updater> {
  if (isTauri) return (await import("./bridge/tauriUpdater")).tauriUpdater;
  return (await import("./bridge/mockUpdater")).mockUpdater;
}

export const updater: Updater = {
  check: async () => (await load()).check(),
  relaunch: async () => (await load()).relaunch(),
};

export type { DownloadProgress, FoundUpdate, Updater } from "./bridge/types";
