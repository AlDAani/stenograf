export type Shell = "mac" | "windows";

export const shell: Shell =
  typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent) ? "windows" : "mac";
