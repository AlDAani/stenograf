import { Row, Section, useSettings } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { Settings } from "../../../lib/types";
import { ReplacementsEditor } from "./replacements/ReplacementsEditor";

export function ReplacementsSection({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const { update } = useSettings();
  return (
    <Section title={t.settings.sections.replacements}>
      <Row stacked>
        <ReplacementsEditor initial={settings.replacements} onChange={(replacements) => update({ replacements })} />
      </Row>
    </Section>
  );
}
