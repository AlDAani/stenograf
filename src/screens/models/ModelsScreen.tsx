import { useSettings } from "../../features/settings";
import { useI18n } from "../../i18n";
import type { ScreenProps } from "../../lib/nav";
import { ErrorBanner } from "./components/ErrorBanner";
import { FirstRunCard } from "./components/FirstRunCard";
import { ModelCard } from "./components/ModelCard";
import { ModelsSkeleton } from "./components/ModelsSkeleton";
import { useModelsScreen } from "./hooks/useModelsScreen";
import "./components/ModelCard.css";
import "./ModelsScreen.css";

export default function ModelsScreen(_props: ScreenProps) {
  const { t } = useI18n();
  const { loadError: settingsError, reload: reloadSettings, saveState, retrySave } = useSettings();
  const s = useModelsScreen();
  const { models } = s;

  const anyInstalled = models?.some((m) => m.installed) ?? false;
  const featured = models ? (models.find((m) => m.info.recommended) ?? models[0]) : undefined;
  const firstRun = models !== null && !anyInstalled && featured !== undefined;
  const rest = firstRun ? (models ?? []).filter((m) => m !== featured) : (models ?? []);

  return (
    <div className="models-screen scroll">
      <div className="models-inner">
        <header className="models-header">
          <h1>{t.models.title}</h1>
        </header>

        {s.loadError && models === null && <ErrorBanner error={s.loadError} onRetry={() => void s.refresh()} />}
        {settingsError && models !== null && <ErrorBanner error={settingsError} onRetry={reloadSettings} />}
        {saveState.kind === "error" && <ErrorBanner error={saveState.error} onRetry={retrySave} />}

        {models === null && !s.loadError && <ModelsSkeleton />}

        {firstRun && featured && (
          <FirstRunCard
            model={featured}
            progress={s.progress[featured.info.id] ?? null}
            error={s.errors[featured.info.id] ?? null}
            actions={s.actions}
          />
        )}

        {rest.length > 0 && (
          <section className="models-list fade-in" aria-label={firstRun ? t.models.otherModels : t.models.title}>
            {firstRun && <h3 className="models-section-title">{t.models.otherModels}</h3>}
            {rest.map((m) => (
              <ModelCard
                key={m.info.id}
                model={m}
                progress={s.progress[m.info.id] ?? null}
                error={s.errors[m.info.id] ?? null}
                active={m.installed && m.info.id === s.activeId}
                confirming={s.confirmId === m.info.id}
                busy={s.busyId === m.info.id}
                canActivate={s.canActivate}
                actions={s.actions}
              />
            ))}
          </section>
        )}
      </div>
    </div>
  );
}
