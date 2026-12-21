import { useSettings } from "../../features/settings";
import { useI18n } from "../../i18n";
import type { ScreenProps } from "../../lib/nav";
import { AboutSection } from "./components/AboutSection";
import { AppearanceSection } from "./components/AppearanceSection";
import { LanguageSection } from "./components/LanguageSection";
import { LoadError } from "./components/LoadError";
import { OutputSection } from "./components/OutputSection";
import { QueueSection } from "./components/QueueSection";
import { RecognitionSection } from "./components/RecognitionSection";
import { ReplacementsSection } from "./components/ReplacementsSection";
import { SaveIndicator } from "./components/SaveIndicator";
import "./SettingsScreen.css";

export default function SettingsScreen({ nav }: ScreenProps) {
  const { t } = useI18n();
  const { settings, loadError, saveState, reload, retrySave } = useSettings();

  return (
    <div className="settings-screen scroll">
      <div className="settings-inner">
        <header className="settings-header">
          <h1>{t.settings.title}</h1>
          <SaveIndicator state={saveState} onRetry={retrySave} />
        </header>

        {loadError && !settings && <LoadError error={loadError} onRetry={reload} />}

        {!settings && !loadError && <div className="settings-loading" aria-busy="true" aria-label={t.settings.loading} />}

        {settings && (
          <div className="settings-sections fade-in">
            <div className="settings-column">
              <RecognitionSection settings={settings} onGetModels={() => nav.go({ name: "models" })} />
              <OutputSection settings={settings} />
              <QueueSection settings={settings} />
              <ReplacementsSection settings={settings} />
            </div>
            <div className="settings-column">
              <LanguageSection settings={settings} />
              <AppearanceSection settings={settings} />
              <AboutSection />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
