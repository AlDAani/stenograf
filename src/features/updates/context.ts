import { createContext, useContext } from "react";

import type { UpdatesContextValue } from "./types";

export const UpdatesContext = createContext<UpdatesContextValue | null>(null);

export function useUpdates(): UpdatesContextValue {
  const value = useContext(UpdatesContext);
  if (!value) throw new Error("useUpdates needs an UpdateProvider");
  return value;
}
