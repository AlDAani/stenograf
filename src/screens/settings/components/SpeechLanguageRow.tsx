import { useId } from "react";

import { Row } from "../../../features/settings";
import { useI18n } from "../../../i18n";
import { BILINGUAL_MODEL, isSpeechLanguage, SPEECH_LANGUAGES } from "../utils/options";

export function SpeechLanguageRow({
  modelId,
  language,
  onChange,
}: {
  modelId: string;
  language: string;
  onChange: (language: string) => void;
}) {
  const { t } = useI18n();
  const id = useId();
  const labels = t.settings.speech.options;

  return (
    <Row label={t.settings.speech.label} htmlFor={id}>
      {modelId === BILINGUAL_MODEL ? (
        <select id={id} className="select settings-select" disabled value="bilingual">
          <option value="bilingual">{t.settings.speech.bilingual}</option>
        </select>
      ) : (
        <select
          id={id}
          className="select settings-select"
          value={isSpeechLanguage(language) ? language : "auto"}
          onChange={(e) => onChange(e.currentTarget.value)}
        >
          {SPEECH_LANGUAGES.map((code) => (
            <option key={code} value={code}>
              {labels[code]}
            </option>
          ))}
        </select>
      )}
    </Row>
  );
}
