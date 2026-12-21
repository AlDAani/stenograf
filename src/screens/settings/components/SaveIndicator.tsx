import { Check, CircleAlert } from "lucide-react";

import type { SaveState } from "../../../features/settings";
import { describeError, useI18n } from "../../../i18n";

export function SaveIndicator({ state, onRetry }: { state: SaveState; onRetry: () => void }) {
  const { t } = useI18n();
  return (
    <div className="settings-save" aria-live="polite">
      {state.kind === "saving" && <span className="settings-save-text faint">{t.settings.saving}</span>}
      {state.kind === "saved" && (
        <span key="saved" className="settings-save-text settings-save-ok fade-in">
          <Check size={14} aria-hidden />
          {t.settings.saved}
        </span>
      )}
      {state.kind === "error" && (
        <span className="settings-save-text settings-error fade-in">
          <CircleAlert size={14} aria-hidden />
          {describeError(t, state.error)}
          <button className="btn btn-quiet btn-sm" onClick={onRetry}>
            {t.settings.retry}
          </button>
        </span>
      )}
    </div>
  );
}
