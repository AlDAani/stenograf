import { useEffect, type RefObject } from "react";
import { rowElement } from "../utils/dom";
import { isOutOfView } from "../utils/scrollToRow";
import type { ListScroll } from "./useListScroll";

export function useFollowPlayback(
  activeIndex: number,
  listRef: RefObject<HTMLDivElement | null>,
  scroll: ListScroll,
  isEditing: () => boolean,
): void {
  useEffect(() => {
    if (activeIndex < 0 || isEditing() || scroll.userScrolledRecently()) return;
    const list = listRef.current;
    const row = rowElement(list, activeIndex);
    if (list && row && isOutOfView(list, row)) scroll.scrollTo(activeIndex, { smooth: true });
  }, [activeIndex, listRef, scroll, isEditing]);
}
