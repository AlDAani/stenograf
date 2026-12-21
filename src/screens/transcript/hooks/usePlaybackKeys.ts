import { useEffect } from "react";
import { SKIP_SECONDS } from "../utils/media";

interface Options {
  togglePlay: () => void;
  skip: (seconds: number) => void;
  isEditing: () => boolean;
}

export function usePlaybackKeys({ togglePlay, skip, isEditing }: Options): void {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || isEditing()) return;
      const target = e.target instanceof HTMLElement ? e.target : null;
      if (target) {
        const field = target.closest("input, textarea, select, [contenteditable='true']");
        // The scrubber is an <input type=range>; the playback keys still work on it.
        if (field && !(field instanceof HTMLInputElement && field.type === "range")) return;
        // Space on an ordinary button keeps pressing that button.
        if (e.code === "Space" && target.closest("button") && !target.closest(".transcript-list")) return;
      }
      if (e.code === "Space" || e.code === "KeyK") {
        e.preventDefault();
        togglePlay();
      } else if (e.code === "KeyJ") {
        e.preventDefault();
        skip(-SKIP_SECONDS);
      } else if (e.code === "KeyL") {
        e.preventDefault();
        skip(SKIP_SECONDS);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [togglePlay, skip, isEditing]);
}
