import { Row, Section, Segmented, SwitchRow, useSettings, type SegmentOption } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { OutputMode, Settings } from "../../../lib/types";
import { FolderPicker } from "./FolderPicker";
import { FormatChips } from "./FormatChips";

const MODES: OutputMode[] = ["libraryOnly", "nextToSource", "folder"];

export function OutputSection({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const { update } = useSettings();
  const s = t.settings.output;
  const modes: SegmentOption<OutputMode>[] = MODES.map((value) => ({ value, label: s.modes[value] }));

  return (
    <Section title={t.settings.sections.output}>
      <Row label={s.label}>
        <Segmented label={s.label} value={settings.outputMode} options={modes} onChange={(outputMode) => update({ outputMode })} />
      </Row>
      {settings.outputMode === "folder" && (
        <Row label={s.folder}>
          <FolderPicker value={settings.outputDir} onChange={(outputDir) => update({ outputDir })} />
        </Row>
      )}
      {settings.outputMode !== "libraryOnly" && (
        <Row label={s.formats}>
          <FormatChips value={settings.autoExport} onChange={(autoExport) => update({ autoExport })} />
        </Row>
      )}
      <SwitchRow
        label={s.timestamps}
        checked={settings.timestampsInText}
        onChange={(timestampsInText) => update({ timestampsInText })}
      />
      <SwitchRow label={s.removeFillers} checked={settings.removeFillers} onChange={(removeFillers) => update({ removeFillers })} />
    </Section>
  );
}
