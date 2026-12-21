import { useCallback } from "react";

import { toast } from "../../../components/Toast";
import { describeError, useI18n } from "../../../i18n";
import { api } from "../../../lib/api";
import { queueStore } from "../store";

export function useAddToQueue(): (paths: string[]) => Promise<boolean> {
  const { t } = useI18n();
  return useCallback(
    async (paths: string[]) => {
      if (paths.length === 0) return false;
      try {
        const added = await api.addPaths(paths);
        queueStore.merge(added);
        if (added.length > 0) return true;
        toast(t.queue.nothingNew);
      } catch (e) {
        toast(describeError(t, e), "danger");
      }
      return false;
    },
    [t],
  );
}
