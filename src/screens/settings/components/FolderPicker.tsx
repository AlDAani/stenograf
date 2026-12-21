import { useState } from "react";
import { FolderOpen } from "lucide-react";

import { describeError, toErrorInfo, useI18n } from "../../../i18n";
import { native } from "../../../lib/api";
import type { ErrorInfo } from "../../../lib/types";

export function FolderPicker({ value, onChange }: { value: string | null; onChange: (dir: string) => void }) {
  const { t } = useI18n();
  const [error, setError] = useState<ErrorInfo | null>(null);

  const pick = async () => {
    try {
      const dir = await native.pickFolder(t.settings.output.folderDialog);
      if (dir) {
        setError(null);
        onChange(dir);
      }
    } catch (e) {
      setError(toErrorInfo(e));
    }
  };

  return (
    <div className="settings-folder fade-in">
      {value ? (
        <span className="settings-path selectable mono" title={value}>
          {value}
        </span>
      ) : (
        <span className="settings-error">{t.settings.output.noFolder}</span>
      )}
      <div className="settings-inline">
        {value && (
          <button
            className="btn btn-quiet btn-sm btn-icon"
            aria-label={t.settings.output.revealFolder}
            title={t.settings.output.reveal}
            onClick={() => void native.reveal(value).catch((e) => setError(toErrorInfo(e)))}
          >
            <FolderOpen size={14} aria-hidden />
          </button>
        )}
        <button className={`btn btn-sm${value ? "" : " btn-primary"}`} onClick={() => void pick()}>
          {value ? t.settings.output.change : t.settings.output.choose}
        </button>
      </div>
      {error && <span className="settings-error">{describeError(t, error)}</span>}
    </div>
  );
}
