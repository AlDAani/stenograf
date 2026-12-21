import { useEffect, type RefObject } from "react";

import { autoScrollSpeed, type DragState } from "../utils/reorder";

export function useDragAutoScroll(
  dragId: string | null,
  dragRef: RefObject<DragState | null>,
  bodyRef: RefObject<HTMLElement | null>,
  onScrolled: (clientY: number) => void,
): void {
  useEffect(() => {
    if (!dragId) return;
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = Math.min(64, now - last);
      last = now;
      const d = dragRef.current;
      const body = bodyRef.current;
      if (d && body) {
        const r = body.getBoundingClientRect();
        const px = autoScrollSpeed(d.clientY, r.top, r.bottom) * (dt / 1000);
        if (px !== 0) {
          // At least 1px a frame: fractional scrollTop steps can be rounded away.
          const before = body.scrollTop;
          body.scrollTop = before + Math.sign(px) * Math.max(1, Math.abs(px));
          if (body.scrollTop !== before) onScrolled(d.clientY);
        }
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [dragId, dragRef, bodyRef, onScrolled]);
}
