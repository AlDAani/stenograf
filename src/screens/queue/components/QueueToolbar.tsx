import { Eraser, FilePlus, FolderPlus, Pause, Play } from "lucide-react";

import { OverflowMenu } from "../../../components/Menu";
import { useI18n } from "../../../i18n";

interface Props {
  running: boolean;
  busy: boolean;
  canStart: boolean;
  canClear: boolean;
  onAddFiles: () => void;
  onAddFolder: () => void;
  onToggleRunning: () => void;
  onClearSettled: () => void;
}

export function QueueToolbar({ running, busy, canStart, canClear, onAddFiles, onAddFolder, onToggleRunning, onClearSettled }: Props) {
  const { t } = useI18n();
  return (
    <div className="queue-toolbar">
      <button type="button" className="btn" onClick={onAddFiles} disabled={busy}>
        <FilePlus size={16} />
        {t.queue.addFiles}
      </button>
      <button type="button" className="btn" onClick={onAddFolder} disabled={busy}>
        <FolderPlus size={16} />
        {t.queue.addFolder}
      </button>
      <button
        type="button"
        className={`btn queue-run${running ? "" : " btn-primary"}`}
        onClick={onToggleRunning}
        disabled={!running && !canStart}
        aria-pressed={running}
      >
        {running ? <Pause size={15} /> : <Play size={15} />}
        {running ? t.queue.pause : t.queue.start}
      </button>
      <OverflowMenu
        items={[{ label: t.queue.clearFinished, icon: <Eraser size={15} />, onSelect: onClearSettled, disabled: !canClear }]}
      />
    </div>
  );
}
