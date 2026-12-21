import { useCallback, useEffect, useState } from "react";
import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, TranscriptSummary } from "../../../lib/types";

/** The library's transcripts; new ones appear without a reload and bump `revision`. */
export function useTranscriptList() {
  const [items, setItems] = useState<TranscriptSummary[] | null>(null);
  const [loadError, setLoadError] = useState<ErrorInfo | null>(null);
  const [revision, setRevision] = useState(0);

  const load = useCallback(() => {
    setLoadError(null);
    api
      .listTranscripts()
      .then(setItems)
      .catch((e) => setLoadError(toErrorInfo(e)));
  }, []);

  useEffect(load, [load]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let alive = true;
    api
      .onTranscriptReady((s) => {
        setItems((prev) => (prev ? [s, ...prev.filter((x) => x.id !== s.id)] : prev));
        setRevision((r) => r + 1);
      })
      .then((u) => {
        if (alive) unlisten = u;
        else u();
      })
      .catch(() => {});
    return () => {
      alive = false;
      unlisten?.();
    };
  }, []);

  const remove = useCallback(async (id: string) => {
    await api.deleteTranscript(id);
    setItems((prev) => (prev ? prev.filter((x) => x.id !== id) : prev));
  }, []);

  return { items, loadError, load, revision, remove };
}
