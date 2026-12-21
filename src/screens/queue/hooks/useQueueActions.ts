import { useCallback, useMemo, useState } from "react";

import { toast } from "../../../components/Toast";
import { queueStore, useAddToQueue } from "../../../features/queue";
import { describeError, useI18n } from "../../../i18n";
import { api, native } from "../../../lib/api";
import type { Nav } from "../../../lib/nav";
import type { Job } from "../../../lib/types";

export type RunCommand = (p: Promise<unknown>) => Promise<unknown>;

export interface RowHandlers {
  open: (job: Job) => void;
  cancel: (job: Job) => void;
  retry: (job: Job) => void;
  remove: (job: Job) => void;
}

export function useQueueActions(nav: Nav, running: boolean) {
  const { t } = useI18n();
  const addToQueue = useAddToQueue();
  const [busy, setBusy] = useState(false);

  const run: RunCommand = useCallback(
    (p) =>
      p.catch((e) => {
        toast(describeError(t, e), "danger");
        void queueStore.reload();
      }),
    [t],
  );

  const add = async (pick: () => Promise<string[]>) => {
    if (busy) return;
    setBusy(true);
    try {
      await addToQueue(await pick());
    } catch (e) {
      toast(describeError(t, e), "danger");
    } finally {
      setBusy(false);
    }
  };

  const addFiles = () => add(() => native.pickFiles(t.queue.pickFilesTitle));
  const addFolder = () =>
    add(async () => {
      const dir = await native.pickFolder(t.queue.pickFolderTitle);
      return dir ? [dir] : [];
    });

  const toggleRunning = async () => {
    const next = !running;
    queueStore.setRunning(next);
    try {
      await (next ? api.startQueue() : api.pauseQueue());
    } catch (e) {
      queueStore.setRunning(!next);
      toast(describeError(t, e), "danger");
    }
  };

  const clearSettled = () => {
    queueStore.removeSettled();
    void run(api.clearFinished());
  };

  const rowHandlers = useMemo<RowHandlers>(
    () => ({
      open: (job) => nav.go({ name: "transcript", id: job.id }),
      cancel: (job) => void run(api.cancelJob(job.id)),
      retry: (job) => void run(api.retryJob(job.id)),
      remove: (job) => {
        queueStore.remove(job.id);
        void run(api.removeJob(job.id));
      },
    }),
    [nav, run],
  );

  return { busy, run, addFiles, addFolder, toggleRunning, clearSettled, rowHandlers };
}
