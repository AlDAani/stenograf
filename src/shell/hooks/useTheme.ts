import { useEffect } from "react";

import { applyTheme } from "../../features/settings";
import type { Settings } from "../../lib/types";

export function useTheme(theme: Settings["theme"] | undefined): void {
  useEffect(() => {
    if (theme) applyTheme(theme);
  }, [theme]);
}
