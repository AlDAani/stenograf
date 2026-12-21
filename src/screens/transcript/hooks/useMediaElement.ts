import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { native } from "../../../lib/api";
import type { MediaStatus } from "../utils/media";

/**
 * Resolves a playable URL for the file and reports the element's time and
 * status upwards. The element is kept in state too, so the transport bar can
 * subscribe to it once it mounts.
 */
export function useMediaElement(
  sourcePath: string,
  mediaRef: RefObject<HTMLMediaElement | null>,
  onTime: (ms: number) => void,
  onStatus: (s: MediaStatus) => void,
) {
  const [src, setSrc] = useState<string | null>(null);
  const [el, setEl] = useState<HTMLMediaElement | null>(null);
  const onTimeRef = useRef(onTime);
  onTimeRef.current = onTime;
  const onStatusRef = useRef(onStatus);
  onStatusRef.current = onStatus;

  useEffect(() => {
    let alive = true;
    setSrc(null);
    onStatusRef.current("loading");
    native
      .mediaUrl(sourcePath)
      .then((u) => {
        if (alive) setSrc(u);
      })
      .catch(() => {
        if (alive) onStatusRef.current("failed");
      });
    return () => {
      alive = false;
    };
  }, [sourcePath]);

  const attach = useCallback(
    (node: HTMLMediaElement | null) => {
      mediaRef.current = node;
      setEl(node);
    },
    [mediaRef],
  );

  useEffect(() => {
    if (!el) return;
    const report = () => onTimeRef.current(el.currentTime * 1000);
    const ready = () => onStatusRef.current("ready");
    const fail = () => onStatusRef.current("failed");
    el.addEventListener("timeupdate", report);
    el.addEventListener("seeked", report);
    el.addEventListener("loadedmetadata", ready);
    el.addEventListener("error", fail);
    // The element may have loaded or failed before the listeners attached.
    if (el.error) fail();
    else if (el.readyState >= 1) ready();
    return () => {
      el.removeEventListener("timeupdate", report);
      el.removeEventListener("seeked", report);
      el.removeEventListener("loadedmetadata", ready);
      el.removeEventListener("error", fail);
    };
  }, [el]);

  return { src, el, attach };
}
