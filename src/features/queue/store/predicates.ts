import type { Job, JobStatus } from "../../../lib/types";

const ACTIVE: JobStatus[] = ["decoding", "transcribing"];

export const isActive = (j: Job) => ACTIVE.includes(j.status);
export const isPending = (j: Job) => j.status === "queued" || isActive(j);
/** Has a result: transcribed, or skipped because an unchanged transcript exists. */
export const isFinished = (j: Job) => j.status === "done" || j.status === "skipped";
/** What clear_finished removes: done, skipped, failed and canceled jobs. */
export const isSettled = (j: Job) => !isPending(j);
