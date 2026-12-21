import { useCallback, useEffect, useState } from "react";
import { api } from "../../../lib/api";
import type { ErrorInfo, RecordingSnapshot } from "../../../lib/types";
import { toErrorInfo } from "../../../i18n";

const IDLE: RecordingSnapshot = { status: "idle", startedAt: null, me: 0, them: 0, progress: 0, error: null };

export function useRecording() {
  const [snap, setSnap] = useState<RecordingSnapshot>(IDLE);
  const [callError, setCallError] = useState<ErrorInfo | null>(null);

  useEffect(() => {
    let alive = true;
    api.recordingState().then((s) => alive && setSnap(s)).catch(() => {});
    const off = api.onRecordingState((s) => alive && setSnap(s));
    return () => {
      alive = false;
      void off.then((u) => u());
    };
  }, []);

  const run = useCallback(async (action: () => Promise<RecordingSnapshot>) => {
    setCallError(null);
    try {
      setSnap(await action());
    } catch (e) {
      setCallError(toErrorInfo(e));
    }
  }, []);

  const start = useCallback(() => run(api.startRecording), [run]);
  const stop = useCallback(() => run(api.stopRecording), [run]);
  const dismiss = useCallback(() => {
    setCallError(null);
    setSnap((s) => (s.status === "error" ? IDLE : s));
  }, []);

  const error = callError ?? (snap.status === "error" ? snap.error : null);
  return { snap, error, start, stop, dismiss };
}
