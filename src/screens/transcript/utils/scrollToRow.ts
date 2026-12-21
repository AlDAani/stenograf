import { prefersReducedMotion } from "./dom";

export interface ScrollOptions {
  smooth: boolean;
  center?: boolean;
}

const MAX_FRAMES = 180;
const MAX_CORRECTIONS = 6;

/**
 * Puts a row at ~30% from the top of the list, or in the centre.
 *
 * Rows use `content-visibility: auto` with a placeholder height, so a row's
 * offsetTop is only an estimate until the rows above it are laid out. Far
 * jumps are instant, and after any jump a frame loop waits for the scroll to
 * settle, measures again and corrects, until it holds or `stillCurrent` says
 * a newer jump or a manual scroll took over.
 */
export function scrollToRow(list: HTMLElement, row: HTMLElement, opts: ScrollOptions, stillCurrent: () => boolean): void {
  const targetTop = () => {
    const h = list.clientHeight;
    const top = opts.center ? row.offsetTop - (h - row.offsetHeight) / 2 : row.offsetTop - h * 0.3;
    return Math.min(Math.max(0, top), Math.max(0, list.scrollHeight - h));
  };
  const first = targetTop();
  const far = Math.abs(first - list.scrollTop) > list.clientHeight * 2;
  const smooth = opts.smooth && !far && !prefersReducedMotion();
  list.scrollTo({ top: first, behavior: smooth ? "smooth" : "auto" });

  let frames = 0;
  let still = 0;
  let corrections = 0;
  let lastTop = list.scrollTop;
  const tick = () => {
    if (!stillCurrent() || !row.isConnected || ++frames > MAX_FRAMES) return;
    const now = list.scrollTop;
    still = Math.abs(now - lastTop) < 0.5 ? still + 1 : 0;
    lastTop = now;
    if (still < 3) {
      requestAnimationFrame(tick);
      return;
    }
    const want = targetTop();
    if (Math.abs(want - now) <= 2 || corrections >= MAX_CORRECTIONS) return;
    corrections++;
    still = 0;
    list.scrollTo({ top: want, behavior: "auto" });
    lastTop = list.scrollTop;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

export function isOutOfView(list: HTMLElement, row: HTMLElement): boolean {
  const viewTop = list.scrollTop;
  const h = list.clientHeight;
  const rowTop = row.offsetTop;
  return rowTop < viewTop + h * 0.1 || rowTop + row.offsetHeight > viewTop + h * 0.78;
}
