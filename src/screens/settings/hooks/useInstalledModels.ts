import { useCallback, useEffect, useRef, useState } from "react";

import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, ModelState } from "../../../lib/types";

export function useInstalledModels() {
  const [models, setModels] = useState<ModelState[] | null>(null);
  const [error, setError] = useState<ErrorInfo | null>(null);
  const alive = useRef(true);

  const refresh = useCallback(() => {
    setError(null);
    api
      .listModels()
      .then((list) => alive.current && setModels(list))
      .catch((e) => alive.current && setError(toErrorInfo(e)));
  }, []);

  useEffect(() => {
    alive.current = true;
    refresh();
    let unlisten: (() => void) | null = null;
    api
      .onModelDownload((p) => {
        if (p.stage === "done") refresh();
      })
      .then((u) => {
        if (alive.current) unlisten = u;
        else u();
      })
      .catch(() => undefined);
    return () => {
      alive.current = false;
      unlisten?.();
    };
  }, [refresh]);

  return { models, error, refresh };
}
