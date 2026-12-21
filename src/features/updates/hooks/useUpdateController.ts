import { useCallback, useEffect, useReducer, useRef } from "react";

import { updater, type FoundUpdate } from "../updater";
import type { UpdateState } from "../types";
import { errorDetail } from "../utils/errors";
import { initialUpdateState, updateReducer } from "../utils/reducer";

export interface CheckOptions {
  /** Silent: a failure keeps the current state. */
  background?: boolean;
  installFound?: boolean;
}

export interface UpdateController {
  state: UpdateState;
  check: (options?: CheckOptions) => Promise<void>;
  install: () => void;
}

export function useUpdateController(queueBusy: boolean): UpdateController {
  const [state, dispatch] = useReducer(updateReducer, initialUpdateState);
  const found = useRef<FoundUpdate | null>(null);
  const stateRef = useRef(state);
  stateRef.current = state;
  const busyRef = useRef(queueBusy);
  busyRef.current = queueBusy;
  const inFlight = useRef(false);

  // Set once the package is on disk; install and relaunch wait until the queue is idle.
  const downloaded = useRef<FoundUpdate | null>(null);

  const finishInstall = useCallback(async () => {
    const update = downloaded.current;
    if (!update || inFlight.current) return;
    inFlight.current = true;
    dispatch({ type: "installed" });
    try {
      await update.install();
      await updater.relaunch();
      found.current = null;
      dispatch({ type: "relaunched" });
    } catch (e) {
      dispatch({ type: "installFailed", detail: errorDetail(e) });
    } finally {
      downloaded.current = null;
      inFlight.current = false;
    }
  }, []);

  const runInstall = useCallback(async () => {
    if (downloaded.current) return finishInstall();
    const update = found.current;
    if (!update || inFlight.current) return;
    inFlight.current = true;
    dispatch({ type: "installStarted" });
    try {
      await update.download((progress) => dispatch({ type: "progress", progress }));
      downloaded.current = update;
    } catch (e) {
      dispatch({ type: "installFailed", detail: errorDetail(e) });
      return;
    } finally {
      inFlight.current = false;
    }
    // A job may have started during the download.
    if (busyRef.current) dispatch({ type: "waitForQueue" });
    else await finishInstall();
  }, [finishInstall]);

  const install = useCallback(() => {
    if (!found.current || inFlight.current) return;
    if (busyRef.current) dispatch({ type: "waitForQueue" });
    else void runInstall();
  }, [runInstall]);

  const check = useCallback(
    async ({ background = false, installFound = false }: CheckOptions = {}) => {
      const status = stateRef.current.status;
      if (inFlight.current || downloaded.current) return;
      if (status === "checking" || status === "downloading" || status === "ready") return;
      if (!background) dispatch({ type: "checkStarted" });
      try {
        const update = await updater.check();
        const previous = found.current;
        found.current = update;
        if (previous && previous !== update) void previous.close().catch(() => undefined);
        if (!update) {
          if (!background || stateRef.current.status !== "upToDate") dispatch({ type: "none" });
          return;
        }
        dispatch({
          type: "found",
          currentVersion: update.currentVersion,
          version: update.version,
          notes: update.notes,
        });
        if (installFound) install();
      } catch (e) {
        if (!background) dispatch({ type: "checkFailed", detail: errorDetail(e) });
      }
    },
    [install],
  );

  useEffect(() => {
    if (state.waitingForQueue && !queueBusy) void runInstall();
  }, [state.waitingForQueue, queueBusy, runInstall]);

  return { state, check, install };
}
