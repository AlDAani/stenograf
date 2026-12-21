import type { QueueState } from "../components/Sidebar";
import { isActive, isPending, useQueue } from "../../features/queue";

export function useQueueStatus(): { pendingCount: number; queueState: QueueState } {
  const { jobs, running } = useQueue();
  const pendingCount = jobs.filter(isPending).length;
  // A paused queue still finishes its current job, so that counts as working.
  const working = jobs.some(isActive) || (running && pendingCount > 0);
  return { pendingCount, queueState: working ? "working" : pendingCount > 0 ? "paused" : "idle" };
}
