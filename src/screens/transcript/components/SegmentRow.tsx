import { memo } from "react";
import { Pencil } from "lucide-react";
import { useI18n } from "../../../i18n";
import type { Segment } from "../../../lib/types";
import type { EditState } from "../hooks/useSegmentEditing";
import type { Range } from "../utils/textMatch";
import { Highlighted } from "./Highlighted";
import { SegmentEditor } from "./SegmentEditor";
import { SpeakerChip } from "./SpeakerChip";

export interface RowHandlers {
  onSeek: (index: number) => void;
  onStartEdit: (index: number) => void;
  onSave: (index: number, text: string) => void;
  onCancelEdit: () => void;
  onFocusIndex: (index: number) => void;
}

interface Props extends RowHandlers {
  segment: Segment;
  /** Set only where the speaker changes. */
  speaker?: string;
  index: number;
  active: boolean;
  focusable: boolean;
  flash: boolean;
  ranges: Range[] | undefined;
  currentRange: number;
  edit: EditState | null;
}

export const SegmentRow = memo(function SegmentRow({
  segment,
  speaker,
  index,
  active,
  focusable,
  flash,
  ranges,
  currentRange,
  edit,
  onSeek,
  onStartEdit,
  onSave,
  onCancelEdit,
  onFocusIndex,
}: Props) {
  const { t, fmt } = useI18n();
  const time = fmt.clock(segment.startMs);
  const cls = ["transcript-row"];
  if (active) cls.push("is-active");
  if (edit) cls.push("is-editing");
  if (flash) cls.push("is-flash");

  return (
    <div className={cls.join(" ")} data-index={index} role="listitem" aria-current={active || undefined}>
      <button
        type="button"
        className="transcript-time mono"
        data-index={index}
        tabIndex={focusable ? 0 : -1}
        aria-label={t.transcript.jumpTo(time)}
        onFocus={() => onFocusIndex(index)}
        onClick={() => onSeek(index)}
      >
        {time}
      </button>
      {edit ? (
        <SegmentEditor
          initial={segment.text}
          saving={edit.saving}
          error={edit.error}
          onSave={(text) => onSave(index, text)}
          onCancel={onCancelEdit}
        />
      ) : (
        <>
          <div className="transcript-text selectable" onDoubleClick={() => onStartEdit(index)}>
            {speaker && (
              <>
                <SpeakerChip speaker={speaker} />
                <br />
              </>
            )}
            <Highlighted text={segment.text} ranges={ranges} current={currentRange} />
          </div>
          {/* Out of the tab order: F2 on the timecode edits too. */}
          <button
            type="button"
            className="btn btn-quiet btn-icon btn-sm transcript-row-edit"
            tabIndex={-1}
            aria-label={t.transcript.edit}
            title={t.transcript.editHint}
            onClick={() => onStartEdit(index)}
          >
            <Pencil size={14} />
          </button>
        </>
      )}
    </div>
  );
});
