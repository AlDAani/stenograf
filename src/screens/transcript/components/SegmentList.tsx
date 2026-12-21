import type { KeyboardEvent, RefObject } from "react";
import { useI18n } from "../../../i18n";
import type { Segment } from "../../../lib/types";
import type { EditState } from "../hooks/useSegmentEditing";
import { timeButton } from "../utils/dom";
import type { MatchRef } from "../utils/findMatches";
import type { Range } from "../utils/textMatch";
import { SegmentRow, type RowHandlers } from "./SegmentRow";
import "./SegmentList.css";

interface Props extends RowHandlers {
  segments: Segment[];
  activeIndex: number;
  focusIndex: number;
  flashIndex: number;
  matchMap: Map<number, Range[]>;
  current: MatchRef | null;
  edit: EditState | null;
  listRef: RefObject<HTMLDivElement | null>;
  onUserScroll: () => void;
}

const SCROLL_KEYS = new Set(["PageUp", "PageDown", "Home", "End", "ArrowUp", "ArrowDown"]);

function isTimeButton(target: EventTarget): target is HTMLElement {
  return target instanceof HTMLElement && target.classList.contains("transcript-time");
}

function nextIndex(e: KeyboardEvent, index: number, count: number): number {
  if (e.key === "ArrowDown") return Math.min(count - 1, index + 1);
  if (e.key === "ArrowUp") return Math.max(0, index - 1);
  if (e.key === "Home" && (e.metaKey || e.ctrlKey)) return 0;
  if (e.key === "End" && (e.metaKey || e.ctrlKey)) return count - 1;
  return -1;
}

/**
 * Rows are memoized and get only the props that concern them, so moving the
 * playback highlight re-renders two rows. Off-screen rows skip layout through
 * `content-visibility: auto`, which keeps long transcripts smooth without windowing.
 */
export function SegmentList(props: Props) {
  const { segments, activeIndex, focusIndex, flashIndex, matchMap, current, edit, listRef, onUserScroll } = props;
  const { t } = useI18n();

  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (SCROLL_KEYS.has(e.key)) onUserScroll();
    if (!isTimeButton(e.target)) return;
    const index = Number(e.target.dataset.index);
    if (!Number.isFinite(index)) return;
    if (e.key === "F2") {
      e.preventDefault();
      props.onStartEdit(index);
      return;
    }
    const next = nextIndex(e, index, segments.length);
    if (next < 0 || next === index) return;
    e.preventDefault();
    props.onFocusIndex(next);
    timeButton(listRef.current, next)?.focus({ preventScroll: false });
  };

  return (
    <div
      ref={listRef}
      className="transcript-list scroll"
      role="list"
      aria-label={t.transcript.text}
      onWheel={onUserScroll}
      onTouchMove={onUserScroll}
      onPointerDown={(e) => {
        // A press outside the rows' box is on the scrollbar.
        if (e.target === e.currentTarget) onUserScroll();
      }}
      onKeyDown={onKeyDown}
      onKeyUp={(e) => {
        // Space on a timecode toggles playback; keep the button from also seeking on release.
        if (e.key === " " && isTimeButton(e.target)) e.preventDefault();
      }}
    >
      {segments.map((s, i) => (
        <SegmentRow
          key={i}
          segment={s}
          speaker={s.speaker && s.speaker !== segments[i - 1]?.speaker ? s.speaker : undefined}
          index={i}
          active={i === activeIndex}
          focusable={i === focusIndex}
          flash={i === flashIndex}
          ranges={matchMap.get(i)}
          currentRange={current && current.seg === i ? current.k : -1}
          edit={edit && edit.index === i ? edit : null}
          onSeek={props.onSeek}
          onStartEdit={props.onStartEdit}
          onSave={props.onSave}
          onCancelEdit={props.onCancelEdit}
          onFocusIndex={props.onFocusIndex}
        />
      ))}
    </div>
  );
}
