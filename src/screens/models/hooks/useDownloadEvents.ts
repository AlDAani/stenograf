import { useEffect, useRef } from "react";

import { api } from "../../../lib/api";
import type { DownloadProgress } from "../../../lib/types";

export function useDownloadEvents(handler: (progress: DownloadProgress) => void): void {
  const latest = useRef(handler);
  latest.current = handler;

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let disposed = false;
    api
      .onModelDownload((p) => latest.current(p))
      .then((u) => {
        if (disposed) u();
        else unlisten = u;
      })
      .catch(() => undefined);
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
}
