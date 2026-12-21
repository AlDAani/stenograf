import { Row, Section, Segmented, useSettings, type SegmentOption } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { Settings, UiLanguage } from "../../../lib/types";

const UI_LANGUAGES: UiLanguage[] = ["system", "ru", "en"];

export function LanguageSection({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const { update } = useSettings();
  const i = t.settings.interface;
  const options: SegmentOption<UiLanguage>[] = UI_LANGUAGES.map((value) => ({ value, label: i.options[value] }));

  return (
    <Section title={t.settings.sections.language}>
      <Row label={i.label}>
        <Segmented
          label={i.label}
          value={settings.uiLanguage ?? "system"}
          options={options}
          onChange={(uiLanguage) => update({ uiLanguage })}
        />
      </Row>
    </Section>
  );
}
