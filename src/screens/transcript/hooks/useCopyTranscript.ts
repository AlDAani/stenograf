import { useCallback, useEffect, useRef, useState } from "react";
import { api, native } from "../../../lib/api";
import type { ExportOptions } from "../../../lib/types";

export type CopyState = "idle" | "busy" | "done" | "error";

const RESET_MS = 1800;

export function useCopyTranscript(id: string, options: ExportOptions) {
  const [state, setState] = useState<CopyState>("idle");
  const timer = useRef<number | undefined>(undefined);
  const busy = useRef(false);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const copy = useCallback(async () => {
    if (busy.current) return;
    busy.current = true;
    setState("busy");
    window.clearTimeout(timer.current);
    try {
      const text = await api.renderTranscript(id, "txt", options);
      await native.copyText(text);
      setState("done");
    } catch {
      setState("error");
    }
    busy.current = false;
    timer.current = window.setTimeout(() => setState("idle"), RESET_MS);
  }, [id, options]);

  return { state, copy };
}
