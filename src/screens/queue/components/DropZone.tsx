import { FilePlus, FolderPlus, Upload } from "lucide-react";

import { useI18n } from "../../../i18n";
import { SUPPORTED_FORMATS } from "../utils/paths";
import "./DropZone.css";

interface Props {
  busy: boolean;
  onFiles: () => void;
  onFolder: () => void;
}

export function DropZone({ busy, onFiles, onFolder }: Props) {
  const { t } = useI18n();
  return (
    <div className="queue-drop fade-in">
      <div className="queue-drop-art" aria-hidden>
        <Upload size={26} strokeWidth={1.75} />
      </div>
      <h2>{t.queue.dropTitle}</h2>
      <div className="queue-drop-actions">
        <button type="button" className="btn btn-primary" onClick={onFiles} disabled={busy}>
          <FilePlus size={16} />
          {t.queue.chooseFiles}
        </button>
        <button type="button" className="btn" onClick={onFolder} disabled={busy}>
          <FolderPlus size={16} />
          {t.queue.chooseFolder}
        </button>
      </div>
      <div className="queue-drop-formats faint">{SUPPORTED_FORMATS}</div>
    </div>
  );
}
