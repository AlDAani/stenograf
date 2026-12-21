import { UpdateChip } from "../../../features/updates";
import { useI18n } from "../../../i18n";
import type { QueueState } from "./sections";

interface Props {
  queueState: QueueState;
  backend: string | null;
  version: string | null;
  onOpenUpdates: () => void;
}

export function SidebarFooter({ queueState, backend, version, onOpenUpdates }: Props) {
  const { t } = useI18n();
  return (
    <footer className="sidebar-footer">
      <UpdateChip onOpenDetails={onOpenUpdates} />
      <div className="sidebar-status">
        <span className={`sidebar-dot sidebar-dot-${queueState}`} aria-hidden />
        <span>{t.shell.status[queueState]}</span>
      </div>
      <div className="sidebar-meta faint tabular">
        {backend ?? "…"}
        {version ? ` · ${version}` : ""}
      </div>
    </footer>
  );
}
