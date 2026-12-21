import { Check, Copy, LoaderCircle } from "lucide-react";
import { useI18n } from "../../../i18n";
import type { CopyState } from "../hooks/useCopyTranscript";

export function CopyButton({ state, onCopy }: { state: CopyState; onCopy: () => void }) {
  const { t } = useI18n();
  const label = state === "done" ? t.transcript.copied : state === "error" ? t.transcript.copyFailed : t.transcript.copy;
  return (
    <button
      type="button"
      className={`btn transcript-copy is-${state}`}
      onClick={onCopy}
      aria-live="polite"
      aria-label={label}
      title={state === "idle" ? label : undefined}
    >
      {state === "done" ? (
        <Check size={15} />
      ) : state === "busy" ? (
        <LoaderCircle size={15} className="transcript-spin" />
      ) : (
        <Copy size={15} />
      )}
      <span className="transcript-copy-label">{label}</span>
    </button>
  );
}
