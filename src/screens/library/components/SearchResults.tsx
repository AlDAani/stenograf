import { SearchX } from "lucide-react";
import { describeError, useI18n } from "../../../i18n";
import type { ErrorInfo, SearchHit } from "../../../lib/types";
import { SEARCH_LIMIT } from "../hooks/useLibrarySearch";
import type { HitGroup } from "../utils/hits";
import { HitGroupCard } from "./HitGroupCard";
import { LibrarySkeleton } from "./LibrarySkeleton";
import "./SearchResults.css";

interface Props {
  groups: HitGroup[];
  hits: SearchHit[] | null;
  terms: string[];
  error: ErrorInfo | null;
  pending: boolean;
  onOpen: (id: string, seekMs?: number) => void;
}

export function SearchResults({ groups, hits, terms, error, pending, onOpen }: Props) {
  const { t, fmt } = useI18n();
  if (error) {
    return (
      <div className="empty fade-in">
        <p>{describeError(t, error)}</p>
      </div>
    );
  }
  if (pending || hits == null) return <LibrarySkeleton />;
  if (groups.length === 0) {
    return (
      <div className="empty library-empty fade-in">
        <SearchX size={36} strokeWidth={1.5} />
        <h2>{t.library.noResults}</h2>
      </div>
    );
  }
  const summary = [
    t.library.matches(hits.length, fmt.number(hits.length)),
    t.library.transcripts(groups.length, fmt.number(groups.length)),
    ...(hits.length >= SEARCH_LIMIT ? [t.library.firstShown(fmt.number(SEARCH_LIMIT))] : []),
  ];
  return (
    <div className="library-results fade-in">
      <div className="library-results-count faint tabular">{summary.join(" · ")}</div>
      {groups.map((g) => (
        <HitGroupCard key={g.id} group={g} terms={terms} onOpen={onOpen} />
      ))}
    </div>
  );
}
