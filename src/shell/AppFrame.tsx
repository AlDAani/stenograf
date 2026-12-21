import { useSettings } from "../features/settings";
import { UpdateProvider } from "../features/updates";
import { I18nProvider } from "../i18n";
import { AppShell, type RenderScreen } from "./AppShell";
import { useTheme } from "./hooks/useTheme";

export function AppFrame({ renderScreen }: { renderScreen: RenderScreen }) {
  const { settings } = useSettings();
  useTheme(settings?.theme);
  return (
    <I18nProvider language={settings?.uiLanguage}>
      <UpdateProvider>
        <AppShell renderScreen={renderScreen} />
      </UpdateProvider>
    </I18nProvider>
  );
}
