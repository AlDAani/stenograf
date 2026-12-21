import { useId } from "react";

import { Section, useSettings } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import type { Settings } from "../../../lib/types";
import { useInstalledModels } from "../hooks/useInstalledModels";
import { ModelRow } from "./ModelRow";
import { SpeechLanguageRow } from "./SpeechLanguageRow";

export function RecognitionSection({ settings, onGetModels }: { settings: Settings; onGetModels: () => void }) {
  const { t } = useI18n();
  const { update } = useSettings();
  const { models, error, refresh } = useInstalledModels();
  const modelSelectId = useId();

  return (
    <Section title={t.settings.sections.recognition}>
      <ModelRow
        id={modelSelectId}
        modelId={settings.modelId}
        models={models}
        error={error}
        onRetry={refresh}
        onChange={(modelId) => update({ modelId })}
        onGetModels={onGetModels}
      />
      <SpeechLanguageRow
        modelId={settings.modelId}
        language={settings.language}
        onChange={(language) => update({ language })}
      />
    </Section>
  );
}
