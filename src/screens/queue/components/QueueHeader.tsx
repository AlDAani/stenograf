import type { ComponentProps } from "react";

import { useI18n } from "../../../i18n";
import type { Job } from "../../../lib/types";
import { QueueSummary } from "./QueueSummary";
import { QueueToolbar } from "./QueueToolbar";
import "./QueueHeader.css";

type Props = { jobs: Job[] } & ComponentProps<typeof QueueToolbar>;

export function QueueHeader({ jobs, ...toolbar }: Props) {
  const { t } = useI18n();
  return (
    <header className="queue-header" data-tauri-drag-region>
      <div className="queue-heading" data-tauri-drag-region>
        <h1 data-tauri-drag-region>{t.queue.title}</h1>
        {jobs.length > 0 && <QueueSummary jobs={jobs} />}
      </div>
      <QueueToolbar {...toolbar} />
    </header>
  );
}
