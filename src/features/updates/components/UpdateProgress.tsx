import { useI18n } from "../../../i18n";

export function UpdateProgress({ progress }: { progress: number | null }) {
  const { t } = useI18n();
  const percent = progress === null ? null : Math.round(progress * 100);
  return (
    <div className="updates-progress fade-in">
      <div
        className={`progress${percent === null ? " indeterminate" : ""}`}
        role="progressbar"
        aria-label={t.updates.downloading}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent ?? undefined}
      >
        <span style={{ width: `${percent ?? 0}%` }} />
      </div>
      <span className="updates-progress-text tabular">
        {percent === null ? t.updates.downloading : t.updates.percent(percent)}
      </span>
    </div>
  );
}
