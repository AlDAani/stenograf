import { useCallback, useRef, useState, type Dispatch, type RefObject, type SetStateAction } from "react";
import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, Transcript } from "../../../lib/types";
import { focusTimeButton } from "../utils/dom";
import { mergeSegments } from "../utils/segments";

export interface EditState {
  index: number;
  saving: boolean;
  error: ErrorInfo | null;
}

export function useSegmentEditing(
  id: string,
  listRef: RefObject<HTMLDivElement | null>,
  setTranscript: Dispatch<SetStateAction<Transcript | null>>,
) {
  const [edit, setEdit] = useState<EditState | null>(null);
  const editRef = useRef<EditState | null>(null);
  editRef.current = edit;

  const isEditing = useCallback(() => editRef.current != null, []);

  const start = useCallback((index: number) => {
    setEdit((e) => (e && e.saving ? e : { index, saving: false, error: null }));
  }, []);

  const cancel = useCallback(() => {
    const index = editRef.current?.index;
    setEdit(null);
    if (index != null) focusTimeButton(listRef.current, index);
  }, [listRef]);

  const save = useCallback(
    (index: number, text: string) => {
      setEdit({ index, saving: true, error: null });
      api
        .updateSegment(id, index, text)
        .then((t) => {
          setTranscript((prev) => (prev ? { ...t, segments: mergeSegments(prev.segments, t.segments) } : t));
          setEdit((e) => (e && e.index === index ? null : e));
          focusTimeButton(listRef.current, index);
        })
        .catch((e) => {
          setEdit((cur) => (cur && cur.index === index ? { index, saving: false, error: toErrorInfo(e) } : cur));
        });
    },
    [id, listRef, setTranscript],
  );

  return { edit, isEditing, start, cancel, save };
}
