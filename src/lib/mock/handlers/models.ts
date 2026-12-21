import type { DownloadProgress, ModelState } from "../../types";
import { MODELS } from "../data/models";
import { emit } from "../events";
import { downloads, installed } from "../state";
import { fail, str, type Command } from "../util";

function modelStates(): ModelState[] {
  return MODELS.map((info) => ({
    info,
    installed: installed.has(info.id),
    downloading: downloads.get(info.id)?.progress ?? null,
  }));
}

function downloadModel(id: string): Promise<void> {
  const info = MODELS.find((m) => m.id === id);
  if (!info) return Promise.reject(fail("notFound", id));
  if (installed.has(id)) return Promise.resolve();
  if (downloads.has(id)) return Promise.reject(fail("download", "already downloading"));

  return new Promise<void>((resolve, reject) => {
    const progress: DownloadProgress = {
      modelId: id,
      receivedBytes: 0,
      totalBytes: info.sizeBytes,
      speedBps: 0,
      stage: "downloading",
      error: null,
    };
    let timer: ReturnType<typeof setInterval> | undefined;
    const finish = () => {
      if (timer) clearInterval(timer);
      downloads.delete(id);
    };
    const cancel = () => {
      finish();
      emit("model-download", { ...progress, stage: "canceled", speedBps: 0 });
      reject(fail("canceled"));
    };
    downloads.set(id, { progress, cancel });
    emit("model-download", progress);

    timer = setInterval(() => {
      const speed = (40 + Math.random() * 20) * 1024 * 1024;
      progress.speedBps = speed;
      progress.receivedBytes = Math.min(info.sizeBytes, progress.receivedBytes + speed / 5);
      if (progress.receivedBytes < info.sizeBytes) {
        emit("model-download", progress);
        return;
      }
      if (timer) clearInterval(timer);
      progress.stage = "verifying";
      progress.speedBps = 0;
      emit("model-download", progress);
      setTimeout(() => {
        if (!downloads.has(id)) return;
        finish();
        installed.add(id);
        emit("model-download", { ...progress, stage: "done" });
        resolve();
      }, 1200);
    }, 200);
  });
}

export const modelCommands: Record<string, Command> = {
  list_models: () => modelStates(),
  download_model: (a) => downloadModel(str(a.id)),
  cancel_download: (a) => {
    downloads.get(str(a.id))?.cancel();
  },
  delete_model: (a) => {
    const id = str(a.id);
    if (downloads.has(id)) throw fail("download", "model is downloading");
    installed.delete(id);
  },
};
