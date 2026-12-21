import { useEffect, useMemo, useState } from "react";
import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, ExportOptions, Settings, Transcript } from "../../../lib/types";

export function useTranscript(id: string) {
  const [transcript, setTranscript] = useState<Transcript | null>(null);
  const [loadError, setLoadError] = useState<ErrorInfo | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);

  useEffect(() => {
    let alive = true;
    setTranscript(null);
    setLoadError(null);
    api
      .getTranscript(id)
      .then((t) => {
        if (alive) setTranscript(t);
      })
      .catch((e) => {
        if (alive) setLoadError(toErrorInfo(e));
      });
    return () => {
      alive = false;
    };
  }, [id]);

  useEffect(() => {
    api
      .getSettings()
      .then(setSettings)
      .catch(() => {});
  }, []);

  const exportOptions = useMemo<ExportOptions>(
    () => ({
      timestampsInText: settings?.timestampsInText ?? false,
      removeFillers: settings?.removeFillers ?? false,
    }),
    [settings],
  );

  const loaded = transcript != null && transcript.id === id ? transcript : null;

  return { transcript: loaded, setTranscript, loadError, settings, exportOptions };
}
