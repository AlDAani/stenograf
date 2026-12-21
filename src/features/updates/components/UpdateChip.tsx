import { ArrowDownCircle, CircleAlert, Clock, LoaderCircle } from "lucide-react";
import type { ReactNode } from "react";

import { useI18n } from "../../../i18n";
import { useUpdates } from "../context";
import "./UpdateChip.css";
import "./spin.css";

export function UpdateChip({ onOpenDetails }: { onOpenDetails?: () => void }) {
  const { t } = useI18n();
  const u = useUpdates();

  let icon: ReactNode;
  let label: string;
  let tone = "";
  let onClick: (() => void) | undefined = onOpenDetails;

  if (u.status === "downloading") {
    icon = <LoaderCircle size={14} className="updates-spin" aria-hidden />;
    label = u.progress === null ? t.updates.chip.downloading : `${t.updates.chip.downloading} ${t.updates.percent(Math.round(u.progress * 100))}`;
  } else if (u.status === "ready") {
    icon = <LoaderCircle size={14} className="updates-spin" aria-hidden />;
    label = t.updates.chip.restarting;
  } else if (u.waitingForQueue) {
    icon = <Clock size={14} aria-hidden />;
    label = t.updates.chip.waiting;
  } else if (u.status === "available" && u.version) {
    icon = <ArrowDownCircle size={14} aria-hidden />;
    label = t.updates.chip.available(u.version);
    onClick = u.install;
  } else if (u.status === "error" && u.error?.kind === "install") {
    icon = <CircleAlert size={14} aria-hidden />;
    label = t.updates.installFailed;
    tone = " update-chip-danger";
  } else {
    return null;
  }

  return (
    <button
      type="button"
      className={`update-chip fade-in${tone}`}
      title={u.waitingForQueue ? t.updates.waiting : u.status === "available" ? t.updates.install : undefined}
      disabled={!onClick}
      onClick={onClick}
    >
      {icon}
      <span className="update-chip-label">{label}</span>
      {u.status === "downloading" && (
        <span className="update-chip-bar" aria-hidden>
          <span style={{ width: `${Math.round((u.progress ?? 0) * 100)}%` }} />
        </span>
      )}
    </button>
  );
}
