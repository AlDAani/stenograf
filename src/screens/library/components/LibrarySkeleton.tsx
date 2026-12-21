import { useI18n } from "../../../i18n";
import "./LibrarySkeleton.css";

const ROWS = [0, 1, 2, 3];

export function LibrarySkeleton() {
  const { t } = useI18n();
  return (
    <div className="library-skeleton" aria-busy="true" aria-label={t.common.loading}>
      {ROWS.map((i) => (
        <div key={i} className="library-skeleton-row" style={{ animationDelay: `${i * 90}ms` }}>
          <span className="library-skeleton-icon" />
          <span className="library-skeleton-lines">
            <span style={{ width: `${46 + ((i * 17) % 30)}%` }} />
            <span style={{ width: `${70 + ((i * 11) % 22)}%` }} />
            <span style={{ width: "34%" }} />
          </span>
        </div>
      ))}
    </div>
  );
}
