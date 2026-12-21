import { useEffect, useState } from "react";

import { api } from "../../../lib/api";
import type { Job, JobStatus } from "../../../lib/types";

const ACTIVE: ReadonlySet<JobStatus> = new Set(["decoding", "transcribing"]);

const activeIds = (jobs: Job[]) => new Set(jobs.filter((j) => ACTIVE.has(j.status)).map((j) => j.id));

function withJob(prev: ReadonlySet<string>, job: Job): ReadonlySet<string> {
  const active = ACTIVE.has(job.status);
  if (active === prev.has(job.id)) return prev;
  const next = new Set(prev);
  if (active) next.add(job.id);
  else next.delete(job.id);
  return next;
}

/** A paused queue still finishes its current job, so an active job counts as busy too. */
export function useQueueBusy(): boolean {
  const [running, setRunning] = useState(false);
  const [active, setActive] = useState<ReadonlySet<string>>(() => new Set());

  useEffect(() => {
    let disposed = false;
    const unlisten: (() => void)[] = [];
    const keep = (p: Promise<() => void>) =>
      p
        .then((u) => {
          if (disposed) u();
          else unlisten.push(u);
        })
        .catch(() => undefined);

    // A new closure per call: the browser mock keeps handlers in a Set, so a shared one is lost on StrictMode's first cleanup.
    keep(api.onQueueRunning((r) => setRunning(r)));
    keep(api.onQueueChanged((jobs) => setActive(activeIds(jobs))));
    keep(api.onJobUpdated((job) => setActive((prev) => withJob(prev, job))));
    api
      .queueRunning()
      .then((r) => !disposed && setRunning(r))
      .catch(() => undefined);
    api
      .listJobs()
      .then((jobs) => !disposed && setActive(activeIds(jobs)))
      .catch(() => undefined);

    return () => {
      disposed = true;
      unlisten.forEach((u) => u());
    };
  }, []);

  return running || active.size > 0;
}
