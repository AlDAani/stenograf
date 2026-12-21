import { useMemo, type ReactNode } from "react";

import { useSettings } from "../settings";
import { UpdatesContext } from "./context";
import { useAutoCheck } from "./hooks/useAutoCheck";
import { useQueueBusy } from "./hooks/useQueueBusy";
import { useUpdateController } from "./hooks/useUpdateController";
import type { UpdatesContextValue } from "./types";

/** Needs a SettingsProvider above it: automatic checks follow settings.autoUpdate. */
export function UpdateProvider({ children }: { children: ReactNode }) {
  const { settings } = useSettings();
  const queueBusy = useQueueBusy();
  const { state, check, install } = useUpdateController(queueBusy);
  useAutoCheck(settings !== null, settings?.autoUpdate ?? false, check);

  const value = useMemo<UpdatesContextValue>(() => ({ ...state, check: () => check(), install }), [state, check, install]);
  return <UpdatesContext.Provider value={value}>{children}</UpdatesContext.Provider>;
}
