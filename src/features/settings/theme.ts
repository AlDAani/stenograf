import type { Settings } from "../../lib/types";

/** "system" leaves the attribute off so base.css follows prefers-color-scheme. */
export function applyTheme(theme: Settings["theme"]): void {
  const root = document.documentElement;
  if (theme === "light" || theme === "dark") root.setAttribute("data-theme", theme);
  else root.removeAttribute("data-theme");
}
