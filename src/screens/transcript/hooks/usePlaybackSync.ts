import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Segment } from "../../../lib/types";
import { skipBy, togglePlayback, type MediaStatus } from "../utils/media";
import { segmentAt } from "../utils/segments";
import type { ListScroll } from "./useListScroll";
import { useFlash } from "./useFlash";

interface Options {
  segments: Segment[];
  loaded: boolean;
  seekMs: number | undefined;
  scroll: ListScroll;
}

export function usePlaybackSync({ segments, loaded, seekMs, scroll }: Options) {
  const [mediaStatus, setMediaStatus] = useState<MediaStatus>("loading");
  const [activeIndex, setActiveIndex] = useState(-1);
  const [focusIndex, setFocusIndex] = useState(0);
  const [flashIndex, flash] = useFlash();
  const mediaRef = useRef<HTMLMediaElement | null>(null);
  const pendingSeek = useRef<number | null>(null);
  const starts = useMemo(() => segments.map((s) => s.startMs), [segments]);
  const startsRef = useRef(starts);
  startsRef.current = starts;

  const onTime = useCallback((ms: number) => {
    setActiveIndex(segmentAt(startsRef.current, ms));
  }, []);

  const onMediaStatus = useCallback((s: MediaStatus) => {
    setMediaStatus(s);
    const m = mediaRef.current;
    if (s === "ready" && m && pendingSeek.current != null) {
      m.currentTime = pendingSeek.current / 1000;
      pendingSeek.current = null;
    }
  }, []);

  useEffect(() => {
    if (!loaded || seekMs == null) return;
    const i = segmentAt(startsRef.current, seekMs);
    setActiveIndex(i);
    if (i >= 0) {
      setFocusIndex(i);
      flash(i);
      requestAnimationFrame(() => scroll.scrollTo(i, { smooth: false, center: true }));
    }
    const m = mediaRef.current;
    if (m && m.readyState >= 1) m.currentTime = seekMs / 1000;
    else pendingSeek.current = seekMs;
  }, [loaded, seekMs, flash, scroll]);

  const togglePlay = useCallback(() => {
    const m = mediaRef.current;
    if (m && !m.error) togglePlayback(m);
  }, []);

  const skip = useCallback((seconds: number) => {
    const m = mediaRef.current;
    if (m && !m.error && m.readyState >= 1) skipBy(m, seconds);
  }, []);

  const seekTo = useCallback((index: number) => {
    setActiveIndex(index);
    setFocusIndex(index);
    const m = mediaRef.current;
    const start = startsRef.current[index];
    if (m && !m.error && m.readyState >= 1 && start != null) {
      m.currentTime = start / 1000;
      void m.play().catch(() => {});
    }
  }, []);

  return {
    mediaRef,
    mediaStatus,
    activeIndex,
    focusIndex,
    setFocusIndex,
    flashIndex,
    onTime,
    onMediaStatus,
    togglePlay,
    skip,
    seekTo,
  };
}
