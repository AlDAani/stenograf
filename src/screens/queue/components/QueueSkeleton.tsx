import { useI18n } from "../../../i18n";
import "./JobRow/JobRow.css";
import "./QueueList.css";
import "./QueueSkeleton.css";

export function QueueSkeleton() {
  const { t } = useI18n();
  return (
    <ol className="queue-list" aria-busy="true" aria-label={t.common.loading}>
      {[0, 1, 2].map((i) => (
        <li key={i} className="queue-row queue-row-skeleton">
          <span className="queue-grip queue-grip-empty" />
          <span className="queue-row-icon" />
          <div className="queue-row-main">
            <span className="queue-skel queue-skel-title" />
            <span className="queue-skel queue-skel-meta" />
          </div>
        </li>
      ))}
    </ol>
  );
}
