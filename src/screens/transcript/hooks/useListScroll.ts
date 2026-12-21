import { useCallback, useMemo, useRef, type RefObject } from "react";
import { rowElement } from "../utils/dom";
import { scrollToRow, type ScrollOptions } from "../utils/scrollToRow";

/** After the user scrolls the list, playback stops pulling it along for this long. */
const MANUAL_SCROLL_HOLD_MS = 4000;

export interface ListScroll {
  scrollTo: (index: number, opts: ScrollOptions) => void;
  markUserScroll: () => void;
  userScrolledRecently: () => boolean;
}

export function useListScroll(listRef: RefObject<HTMLDivElement | null>): ListScroll {
  const lastManualScroll = useRef(0);
  const token = useRef(0);

  const scrollTo = useCallback(
    (index: number, opts: ScrollOptions) => {
      const list = listRef.current;
      const row = rowElement(list, index);
      if (!list || !row) return;
      const mine = ++token.current;
      const manualAtStart = lastManualScroll.current;
      scrollToRow(list, row, opts, () => token.current === mine && lastManualScroll.current === manualAtStart);
    },
    [listRef],
  );

  const markUserScroll = useCallback(() => {
    lastManualScroll.current = Date.now();
  }, []);

  const userScrolledRecently = useCallback(() => Date.now() - lastManualScroll.current < MANUAL_SCROLL_HOLD_MS, []);

  return useMemo(() => ({ scrollTo, markUserScroll, userScrolledRecently }), [scrollTo, markUserScroll, userScrolledRecently]);
}
