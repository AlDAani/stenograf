import { FileText } from "lucide-react";
import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo } from "../../../lib/types";
import { BackButton } from "./BackButton";

export function TranscriptLoadError({ error, onBack }: { error: ErrorInfo; onBack: () => void }) {
  const { t } = useI18n();
  return (
    <div className="transcript">
      <header className="transcript-header" data-tauri-drag-region>
        <BackButton onBack={onBack} />
      </header>
      <div className="empty transcript-state fade-in">
        <FileText size={36} strokeWidth={1.5} />
        <h2>{t.transcript.openFailed}</h2>
        <p className="muted">{describeError(t, error)}</p>
        <button type="button" className="btn" onClick={onBack}>
          {t.transcript.toLibrary}
        </button>
      </div>
    </div>
  );
}
