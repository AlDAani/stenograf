import type { FoundUpdate, Updater } from "./types";

const CHECK_TIMEOUT_MS = 30_000;

export const tauriUpdater: Updater = {
  async check() {
    const { check } = await import("@tauri-apps/plugin-updater");
    const update = await check({ timeout: CHECK_TIMEOUT_MS });
    if (!update) return null;
    const found: FoundUpdate = {
      currentVersion: update.currentVersion,
      version: update.version,
      notes: update.body?.trim() || null,
      async download(onProgress) {
        let received = 0;
        let total: number | null = null;
        await update.download((event) => {
          if (event.event === "Started") total = event.data.contentLength ?? null;
          else if (event.event === "Progress") received += event.data.chunkLength;
          else received = total ?? received;
          onProgress({ received, total });
        });
      },
      install: () => update.install(),
      close: () => update.close(),
    };
    return found;
  },
  async relaunch() {
    const { relaunch } = await import("@tauri-apps/plugin-process");
    await relaunch();
  },
};
