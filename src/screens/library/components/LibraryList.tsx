import { useI18n } from "../../../i18n";
import type { TranscriptSummary } from "../../../lib/types";
import { LibraryItem } from "./LibraryItem";
import "./LibraryList.css";

interface Props {
  items: TranscriptSummary[];
  modelName: (id: string) => string;
  onOpen: (id: string) => void;
  onDelete: (id: string) => Promise<void>;
}

export function LibraryList({ items, modelName, onOpen, onDelete }: Props) {
  const { t } = useI18n();
  return (
    <ul className="library-list fade-in" aria-label={t.library.list}>
      {items.map((item) => (
        <LibraryItem key={item.id} item={item} model={modelName(item.modelId)} onOpen={onOpen} onDelete={onDelete} />
      ))}
    </ul>
  );
}
