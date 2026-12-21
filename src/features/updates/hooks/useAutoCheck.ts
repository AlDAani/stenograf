import { useEffect, useRef } from "react";

import type { CheckOptions } from "./useUpdateController";

const FIRST_CHECK_MS = 3_000;
const RECHECK_MS = 6 * 60 * 60 * 1000;

/**
 * The launch check installs what it finds; later checks only surface it, so an
 * open window is never restarted under someone reading a transcript.
 */
export function useAutoCheck(
  ready: boolean,
  enabled: boolean,
  check: (options?: CheckOptions) => Promise<void>,
): void {
  const enabledRef = useRef(enabled);
  enabledRef.current = enabled;
  const checkRef = useRef(check);
  checkRef.current = check;

  useEffect(() => {
    if (!ready) return;
    const first = window.setTimeout(() => {
      if (enabledRef.current) void checkRef.current({ background: true, installFound: true });
    }, FIRST_CHECK_MS);
    const every = window.setInterval(() => {
      if (enabledRef.current) void checkRef.current({ background: true });
    }, RECHECK_MS);
    return () => {
      window.clearTimeout(first);
      window.clearInterval(every);
    };
  }, [ready]);
}
