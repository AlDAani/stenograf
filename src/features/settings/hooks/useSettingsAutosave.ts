import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, Settings } from "../../../lib/types";
import type { SaveState, SettingsContextValue } from "../types";

const SAVE_DELAY_MS = 400;
const SAVED_VISIBLE_MS = 1800;

export function useSettingsAutosave(): SettingsContextValue {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [loadError, setLoadError] = useState<ErrorInfo | null>(null);
  const [saveState, setSaveState] = useState<SaveState>({ kind: "idle" });

  const latest = useRef<Settings | null>(null);
  const dirty = useRef<Settings | null>(null);
  const timer = useRef<number | null>(null);
  const savedTimer = useRef<number | null>(null);
  // Saves run one after another so an older one can never land after a newer one.
  const chain = useRef<Promise<unknown>>(Promise.resolve());
  const mounted = useRef(true);

  const flush = useCallback(() => {
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
    const pending = dirty.current;
    if (!pending) return;
    dirty.current = null;
    if (mounted.current) setSaveState({ kind: "saving" });
    const run = chain.current.then(() => api.saveSettings(pending));
    chain.current = run.catch(() => undefined);
    run
      .then((stored) => {
        if (!mounted.current || dirty.current) return;
        if (latest.current === pending) {
          latest.current = stored;
          setSettings(stored);
        }
        setSaveState({ kind: "saved" });
        if (savedTimer.current !== null) window.clearTimeout(savedTimer.current);
        savedTimer.current = window.setTimeout(() => mounted.current && setSaveState({ kind: "idle" }), SAVED_VISIBLE_MS);
      })
      .catch((e) => {
        // Kept so the next edit or the retry button sends it again.
        if (!dirty.current) dirty.current = pending;
        if (mounted.current) setSaveState({ kind: "error", error: toErrorInfo(e) });
      });
  }, []);

  const reload = useCallback(() => {
    setLoadError(null);
    chain.current
      .then(() => api.getSettings())
      .then((s) => {
        if (!mounted.current || dirty.current) return;
        latest.current = s;
        setSettings(s);
      })
      .catch((e) => mounted.current && setLoadError(toErrorInfo(e)));
  }, []);

  useEffect(() => {
    mounted.current = true;
    reload();
    const onLeave = () => flush();
    window.addEventListener("beforeunload", onLeave);
    window.addEventListener("pagehide", onLeave);
    return () => {
      window.removeEventListener("beforeunload", onLeave);
      window.removeEventListener("pagehide", onLeave);
      mounted.current = false;
      if (savedTimer.current !== null) window.clearTimeout(savedTimer.current);
      flush();
    };
  }, [reload, flush]);

  const update = useCallback(
    (patch: Partial<Settings>) => {
      const prev = latest.current;
      if (!prev) return;
      const next = { ...prev, ...patch };
      latest.current = next;
      dirty.current = next;
      setSettings(next);
      if (timer.current !== null) window.clearTimeout(timer.current);
      timer.current = window.setTimeout(flush, SAVE_DELAY_MS);
    },
    [flush],
  );

  return useMemo(
    () => ({ settings, loadError, saveState, update, reload, retrySave: flush }),
    [settings, loadError, saveState, update, reload, flush],
  );
}
