import { useEffect, useRef, useState } from "react";

const EVENTS = ["timeupdate", "seeked", "durationchange", "loadedmetadata", "play", "pause", "ratechange", "ended"];

/** The transport bar's own clock, so the segment list does not re-render on every timeupdate. */
export function useTransportState(media: HTMLMediaElement | null) {
  const [time, setTime] = useState(0);
  const [duration, setDuration] = useState(0);
  const [paused, setPaused] = useState(true);
  const [rate, setRate] = useState(1);
  const scrubbing = useRef(false);

  useEffect(() => {
    if (!media) return;
    const sync = () => {
      if (!scrubbing.current) setTime(media.currentTime);
      setDuration(Number.isFinite(media.duration) ? media.duration : 0);
      setPaused(media.paused);
      setRate(media.playbackRate);
    };
    EVENTS.forEach((ev) => media.addEventListener(ev, sync));
    sync();
    return () => EVENTS.forEach((ev) => media.removeEventListener(ev, sync));
  }, [media]);

  return { time, setTime, duration, paused, rate, scrubbing };
}
