import { FilePlus } from "lucide-react";

import { useI18n } from "../../i18n";
import "./DropOverlay.css";

export function DropOverlay({ visible }: { visible: boolean }) {
  const { t } = useI18n();
  return (
    <div className={`drop-overlay${visible ? " is-visible" : ""}`} aria-hidden={!visible}>
      <div className="drop-overlay-frame">
        <div className="drop-overlay-icon">
          <FilePlus size={28} strokeWidth={1.75} />
        </div>
        <div className="drop-overlay-title">{t.shell.dropToAdd}</div>
      </div>
    </div>
  );
}
