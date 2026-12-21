import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo } from "../../../lib/types";

interface Props {
  initial: string;
  saving: boolean;
  error: ErrorInfo | null;
  onSave: (text: string) => void;
  onCancel: () => void;
}

export function SegmentEditor({ initial, saving, error, onSave, onCancel }: Props) {
  const { t } = useI18n();
  const [value, setValue] = useState(initial);
  const ref = useRef<HTMLTextAreaElement>(null);
  // Set once Enter, Escape or blur decided the outcome, so the blur that follows
  // while the row unmounts does not decide it again.
  const decided = useRef(false);

  useLayoutEffect(() => {
    const ta = ref.current;
    if (!ta) return;
    ta.focus({ preventScroll: true });
    ta.setSelectionRange(ta.value.length, ta.value.length);
  }, []);

  useLayoutEffect(() => {
    const ta = ref.current;
    if (!ta) return;
    ta.style.height = "auto";
    ta.style.height = `${ta.scrollHeight}px`;
  }, [value]);

  useEffect(() => {
    if (!error) return;
    decided.current = false;
    ref.current?.focus({ preventScroll: true });
  }, [error]);

  const commit = () => {
    if (decided.current || saving) return;
    const text = value.replace(/\s+/g, " ").trim();
    decided.current = true;
    if (!text || text === initial.trim()) onCancel();
    else onSave(text);
  };

  return (
    <div className="transcript-edit">
      <textarea
        ref={ref}
        className="transcript-edit-input"
        value={value}
        rows={1}
        readOnly={saving}
        spellCheck
        aria-label={t.transcript.segmentText}
        aria-invalid={error ? true : undefined}
        onChange={(e) => setValue(e.target.value.replace(/[\r\n]+/g, " "))}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            if (!e.shiftKey && !e.nativeEvent.isComposing) commit();
          } else if (e.key === "Escape") {
            e.preventDefault();
            e.stopPropagation();
            decided.current = true;
            onCancel();
          }
        }}
        onBlur={commit}
      />
      {saving && <LoaderCircle size={14} className="transcript-edit-spin" aria-label={t.transcript.saving} />}
      {error && <div className="transcript-edit-error">{describeError(t, error)}</div>}
    </div>
  );
}
