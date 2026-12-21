import { Section, SwitchRow, useSettings } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { Settings } from "../../../lib/types";

export function QueueSection({ settings }: { settings: Settings }) {
  const { t } = useI18n();
  const { update } = useSettings();
  return (
    <Section title={t.settings.sections.queue}>
      <SwitchRow
        label={t.settings.queue.skipUnchanged}
        checked={settings.skipUnchanged}
        onChange={(skipUnchanged) => update({ skipUnchanged })}
      />
      <SwitchRow label={t.settings.queue.autoStart} checked={settings.autoStart} onChange={(autoStart) => update({ autoStart })} />
    </Section>
  );
}
