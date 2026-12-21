import { useI18n } from "../../../i18n";
import { Row, SwitchRow, useSettings } from "../../settings";
import { useUpdates } from "../context";
import { ReleaseNotes } from "./ReleaseNotes";
import { UpdateStatusRow } from "./UpdateStatusRow";
import "./UpdateSection.css";

/** Rows for a settings card; the caller provides the card. */
export function UpdateSection() {
  const { t } = useI18n();
  const { settings, update } = useSettings();
  const u = useUpdates();
  const showNotes = u.version !== null && u.notes !== null && u.status !== "upToDate";

  return (
    <>
      <UpdateStatusRow />
      {showNotes && u.version && u.notes && (
        <Row stacked>
          <div className="updates-details fade-in">
            <div className="updates-versions tabular">
              <span className="faint">{t.updates.currentVersion}</span>
              <span>{u.currentVersion}</span>
              <span className="faint">{t.updates.newVersion}</span>
              <span>{u.version}</span>
            </div>
            <h3 className="updates-notes-title">{t.updates.notes}</h3>
            <ReleaseNotes source={u.notes} />
          </div>
        </Row>
      )}
      {settings && (
        <SwitchRow label={t.updates.auto} checked={settings.autoUpdate} onChange={(autoUpdate) => update({ autoUpdate })} />
      )}
    </>
  );
}
