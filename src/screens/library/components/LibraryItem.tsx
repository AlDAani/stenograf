import { memo } from "react";
import { FileText } from "lucide-react";
import { useI18n } from "../../../i18n";
import type { TranscriptSummary } from "../../../lib/types";
import { useDeleteConfirm } from "../hooks/useDeleteConfirm";
import { DeleteControl } from "./DeleteControl";

interface Props {
  item: TranscriptSummary;
  model: string;
  onOpen: (id: string) => void;
  onDelete: (id: string) => Promise<void>;
}

export const LibraryItem = memo(function LibraryItem({ item, model, onOpen, onDelete }: Props) {
  const { t, fmt } = useI18n();
  const confirm = useDeleteConfirm(() => onDelete(item.id));

  return (
    <li className={`library-item${confirm.confirming ? " is-confirming" : ""}`}>
      <button type="button" className="library-item-main" onClick={() => onOpen(item.id)}>
        <span className="library-item-icon" aria-hidden>
          <FileText size={18} strokeWidth={1.75} />
        </span>
        <span className="library-item-content">
          <span className="library-item-title">{item.title}</span>
          {item.preview && <span className="library-item-preview">{item.preview}</span>}
          <span className="library-item-meta tabular">
            <span>{fmt.duration(item.durationMs)}</span>
            <span>{fmt.date(item.createdAt)}</span>
            <span>{model}</span>
            <span>{t.common.words(item.wordCount, fmt.number(item.wordCount))}</span>
          </span>
        </span>
      </button>
      <DeleteControl title={item.title} confirm={confirm} />
    </li>
  );
});
