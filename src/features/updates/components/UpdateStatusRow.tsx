import { Download, RefreshCw } from "lucide-react";

import { useI18n } from "../../../i18n";
import { Row } from "../../settings";
import { useUpdates } from "../context";
import { UpdateStatusText } from "./UpdateStatusText";

export function UpdateStatusRow() {
  const { t } = useI18n();
  const u = useUpdates();
  const canInstall = u.version !== null && (u.status === "available" || u.error?.kind === "install");
  const busy = u.status === "downloading" || u.status === "ready";

  return (
    <Row label={t.updates.title}>
      <div className="updates-row">
        <span className="updates-live" aria-live="polite">
          <UpdateStatusText />
        </span>
        {!busy && !u.waitingForQueue && (canInstall ? (
          <button className="btn btn-sm btn-primary" onClick={u.install}>
            <Download size={14} aria-hidden />
            {t.updates.install}
          </button>
        ) : (
          <button className="btn btn-sm" disabled={u.status === "checking"} onClick={() => void u.check()}>
            <RefreshCw size={14} aria-hidden />
            {t.updates.check}
          </button>
        ))}
      </div>
    </Row>
  );
}
