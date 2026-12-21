import { useState } from "react";
import { FolderOpen } from "lucide-react";

import { Row, Section } from "../../../features/settings";
import { UpdateSection } from "../../../features/updates";
import { describeError, toErrorInfo, useI18n } from "../../../i18n";
import { native } from "../../../lib/api";
import type { ErrorInfo } from "../../../lib/types";
import { useAppInfo } from "../../../features/app-info";

export function AboutSection() {
  const { t } = useI18n();
  const info = useAppInfo();
  const [error, setError] = useState<ErrorInfo | null>(null);
  const a = t.settings.about;

  const reveal = (dir: string) =>
    void native
      .reveal(dir)
      .then(() => setError(null))
      .catch((e) => setError(toErrorInfo(e)));

  return (
    <Section title={t.settings.sections.about}>
      <Row label={a.version}>
        <span className="tabular muted">{info?.version ?? "—"}</span>
      </Row>
      <Row label={a.backend}>
        <span className="muted">{info?.backend ?? "—"}</span>
      </Row>
      <Row label={a.dataDir}>
        <div className="settings-folder">
          <span className="settings-path selectable mono" title={info?.dataDir}>
            {info?.dataDir ?? "—"}
          </span>
          {info && (
            <button className="btn btn-sm" onClick={() => reveal(info.dataDir)}>
              <FolderOpen size={14} aria-hidden />
              {info.os === "windows" ? a.open : a.reveal}
            </button>
          )}
          {error && <span className="settings-error">{describeError(t, error)}</span>}
        </div>
      </Row>
      <UpdateSection />
    </Section>
  );
}
