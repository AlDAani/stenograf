import { Globe } from "lucide-react";

import { useI18n } from "../../../i18n";

/** An empty list means a multilingual model. */
export function LanguageChips({ languages }: { languages: string[] }) {
  const { t } = useI18n();
  if (languages.length === 0) {
    return (
      <span className="badge models-lang">
        <Globe size={12} aria-hidden />
        {t.models.anyLanguage}
      </span>
    );
  }
  return (
    <>
      {languages.map((l) => (
        <span key={l} className="badge models-lang models-lang-code">
          {l}
        </span>
      ))}
    </>
  );
}
