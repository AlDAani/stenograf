import type { Updater } from "./types";

const CURRENT = "0.1.0";
const NEXT = "0.2.0";
const SIZE = 24 * 1024 * 1024;
const STEP_MS = 120;
const INSTALLED_KEY = "stenograf.mock.updateInstalled";

const NOTES = `- Interface in English and Russian
- Updates install by themselves when the queue is idle
- Faster start on large libraries`;

const sleep = (ms: number) => new Promise<void>((resolve) => window.setTimeout(resolve, ms));

const installed = () => sessionStorage.getItem(INSTALLED_KEY) === "1";

export const mockUpdater: Updater = {
  async check() {
    await sleep(900);
    if (installed()) return null;
    return {
      currentVersion: CURRENT,
      version: NEXT,
      notes: NOTES,
      async download(onProgress) {
        let received = 0;
        while (received < SIZE) {
          await sleep(STEP_MS);
          received = Math.min(SIZE, received + SIZE / 30);
          onProgress({ received, total: SIZE });
        }
      },
      async install() {
        sessionStorage.setItem(INSTALLED_KEY, "1");
      },
      close: async () => undefined,
    };
  },
  // A real relaunch never returns; the mock keeps the page so a dev session is not reloaded under it.
  relaunch: () => sleep(600),
};
