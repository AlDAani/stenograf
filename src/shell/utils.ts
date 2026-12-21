import type { Route } from "../lib/nav";

export const IS_MAC = typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

export const SHORTCUT_PREFIX = IS_MAC ? "⌘" : "Ctrl+";

/**
 * Removing a focused element fires no blur, so editors that save on blur
 * (transcript segments) would drop a half-typed edit when a shortcut or a drop
 * switches the screen. Focus outside the screen (the sidebar) stays.
 */
export function releaseScreenFocus(): void {
  const el = document.activeElement;
  if (el instanceof HTMLElement && el.closest(".app-screen")) el.blur();
}

/** Remounts the screen, and replays its fade, only when the route really changes. */
export function routeKey(route: Route): string {
  return route.name === "transcript" ? `transcript:${route.id}` : route.name;
}
