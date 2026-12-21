import { Row, Section, Segmented, useSettings, type SegmentOption } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { Settings } from "../../../lib/types";

const THEMES: Settings["theme"][] = ["system", "light", "dark"];

export function AppearanceSection({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const { update } = useSettings();
  const a = t.settings.appearance;
  const themes: SegmentOption<Settings["theme"]>[] = THEMES.map((value) => ({ value, label: a.themes[value] }));

  return (
    <Section title={t.settings.sections.appearance}>
      <Row label={a.theme}>
        <Segmented label={a.theme} value={settings.theme} options={themes} onChange={(theme) => update({ theme })} />
      </Row>
    </Section>
  );
}
