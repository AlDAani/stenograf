import { Check, CircleAlert, Clock, LoaderCircle } from "lucide-react";

import { useI18n } from "../../../i18n";
import { useUpdates } from "../context";
import { UpdateProgress } from "./UpdateProgress";
import "./spin.css";

export function UpdateStatusText() {
  const { t } = useI18n();
  const u = useUpdates();
  if (u.status === "checking") {
    return (
      <span className="updates-status faint">
        <LoaderCircle size={14} className="updates-spin" aria-hidden />
        {t.updates.checking}
      </span>
    );
  }
  if (u.status === "downloading") return <UpdateProgress progress={u.progress} />;
  if (u.status === "ready") {
    return (
      <span className="updates-status muted">
        <LoaderCircle size={14} className="updates-spin" aria-hidden />
        {t.updates.restarting}
      </span>
    );
  }
  if (u.waitingForQueue) {
    return (
      <span className="updates-status muted">
        <Clock size={14} aria-hidden />
        {t.updates.waiting}
      </span>
    );
  }
  if (u.status === "error" && u.error) {
    const base = u.error.kind === "check" ? t.updates.checkFailed : t.updates.installFailed;
    return (
      <span className="updates-status updates-error" title={u.error.detail ?? undefined}>
        <CircleAlert size={14} aria-hidden />
        {base}
      </span>
    );
  }
  if (u.status === "available" && u.version) {
    return <span className="badge badge-accent">{t.updates.available(u.version)}</span>;
  }
  if (u.status === "upToDate") {
    return (
      <span className="updates-status muted">
        <Check size={14} className="updates-ok" aria-hidden />
        {t.updates.upToDate}
      </span>
    );
  }
  return null;
}
