import type { ReactNode } from "react";

import { SettingsContext } from "./context";
import { useSettingsAutosave } from "./hooks/useSettingsAutosave";

export function SettingsProvider({ children }: { children: ReactNode }) {
  const value = useSettingsAutosave();
  return <SettingsContext.Provider value={value}>{children}</SettingsContext.Provider>;
}
