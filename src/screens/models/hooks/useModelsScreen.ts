import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { useSettings } from "../../../features/settings";
import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, ModelState } from "../../../lib/types";
import { startingProgress, syncProgress, without, type ErrorMap, type ProgressMap } from "../utils/maps";
import { useDownloadEvents } from "./useDownloadEvents";

export interface ModelActions {
  download: (id: string) => void;
  cancel: (id: string) => void;
  activate: (id: string) => void;
  askDelete: (id: string | null) => void;
  confirmDelete: (id: string) => void;
}

export function useModelsScreen() {
  const { settings, update } = useSettings();
  const [models, setModels] = useState<ModelState[] | null>(null);
  const [loadError, setLoadError] = useState<ErrorInfo | null>(null);
  const [progress, setProgress] = useState<ProgressMap>({});
  const [errors, setErrors] = useState<ErrorMap>({});
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);

  const settingsRef = useRef(settings);
  settingsRef.current = settings;
  const mounted = useRef(true);
  const inFlight = useRef(new Set<string>());

  const fail = useCallback((id: string, e: unknown) => {
    if (mounted.current) setErrors((m) => ({ ...m, [id]: toErrorInfo(e) }));
  }, []);

  const refresh = useCallback(async (): Promise<ModelState[] | null> => {
    try {
      const list = await api.listModels();
      if (!mounted.current) return list;
      setModels(list);
      setLoadError(null);
      setProgress((prev) => syncProgress(prev, list, inFlight.current));
      return list;
    } catch (e) {
      if (mounted.current) setLoadError(toErrorInfo(e));
      return null;
    }
  }, []);

  const setActive = useCallback(
    (id: string) => {
      const current = settingsRef.current;
      if (current && current.modelId !== id) update({ modelId: id });
    },
    [update],
  );

  const afterDownload = useCallback(
    async (id: string) => {
      const list = await refresh();
      const current = settingsRef.current;
      if (!list || !current) return;
      const activeInstalled = list.some((m) => m.info.id === current.modelId && m.installed);
      const justInstalled = list.some((m) => m.info.id === id && m.installed);
      if (!activeInstalled && justInstalled) setActive(id);
    },
    [refresh, setActive],
  );

  useEffect(() => {
    mounted.current = true;
    void refresh();
    return () => {
      mounted.current = false;
    };
  }, [refresh]);

  useDownloadEvents((p) => {
    if (!mounted.current) return;
    if (p.stage === "downloading" || p.stage === "verifying") {
      setProgress((m) => ({ ...m, [p.modelId]: p }));
      return;
    }
    setProgress((m) => without(m, p.modelId));
    if (p.stage === "done") void afterDownload(p.modelId);
    else if (p.stage === "failed") setErrors((m) => ({ ...m, [p.modelId]: p.error ?? { code: "download", detail: null } }));
  });

  const actions = useMemo<ModelActions>(
    () => ({
      download(id) {
        const size = models?.find((m) => m.info.id === id)?.info.sizeBytes ?? 0;
        setErrors((m) => without(m, id));
        setConfirmId(null);
        setProgress((m) => ({ ...m, [id]: m[id] ?? startingProgress(id, size) }));
        inFlight.current.add(id);
        api
          .downloadModel(id)
          .finally(() => inFlight.current.delete(id))
          .then(() => {
            if (!mounted.current) return;
            setProgress((m) => without(m, id));
            return afterDownload(id);
          })
          .catch((e) => {
            if (!mounted.current) return;
            setProgress((m) => without(m, id));
            const info = toErrorInfo(e);
            if (info.code !== "canceled") setErrors((m) => ({ ...m, [id]: info }));
          });
      },
      cancel(id) {
        api.cancelDownload(id).catch((e) => fail(id, e));
      },
      activate(id) {
        setErrors((m) => without(m, id));
        setActive(id);
      },
      askDelete(id) {
        setConfirmId(id);
      },
      async confirmDelete(id) {
        setBusyId(id);
        try {
          await api.deleteModel(id);
          const list = await refresh();
          if (list && settingsRef.current?.modelId === id) {
            const other = list.find((m) => m.installed && m.info.id !== id);
            if (other) setActive(other.info.id);
          }
          if (mounted.current) setConfirmId(null);
        } catch (e) {
          fail(id, e);
        } finally {
          if (mounted.current) setBusyId(null);
        }
      },
    }),
    [models, refresh, afterDownload, setActive, fail],
  );

  return {
    models,
    loadError,
    refresh,
    progress,
    errors,
    confirmId,
    busyId,
    actions,
    activeId: settings?.modelId ?? null,
    canActivate: settings !== null,
  };
}
