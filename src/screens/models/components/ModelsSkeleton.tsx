import { useI18n } from "../../../i18n";

export function ModelsSkeleton() {
  const { t } = useI18n();
  return (
    <div className="models-list" aria-busy="true" aria-label={t.models.loading}>
      {[0, 1, 2].map((i) => (
        <div key={i} className="card models-card models-skeleton">
          <div className="models-card-main">
            <span className="models-skel-line models-skel-title" />
            <span className="models-skel-line" />
            <span className="models-skel-line models-skel-short" />
          </div>
        </div>
      ))}
    </div>
  );
}
