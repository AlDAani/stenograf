import { useCallback, useMemo, useRef, useState } from "react";
import { Inbox } from "lucide-react";
import { describeError, useI18n } from "../../i18n";
import type { ScreenProps } from "../../lib/nav";
import { useFindShortcut } from "../transcript/hooks/useFindShortcut";
import { useModelName } from "../transcript/hooks/useModelName";
import { getLastLibraryQuery, setPendingFind } from "../transcript/utils/handoff";
import { LibraryHeader } from "./components/LibraryHeader";
import { LibraryList } from "./components/LibraryList";
import { LibrarySkeleton } from "./components/LibrarySkeleton";
import { SearchField } from "./components/SearchField";
import { SearchResults } from "./components/SearchResults";
import { SortSwitch } from "./components/SortSwitch";
import { useLibrarySearch } from "./hooks/useLibrarySearch";
import { useSort } from "./hooks/useSort";
import { useTranscriptList } from "./hooks/useTranscriptList";
import { sortTranscripts } from "./utils/sort";
import "./LibraryScreen.css";

export default function LibraryScreen({ nav }: ScreenProps) {
  const { t, locale } = useI18n();
  const [query, setQuery] = useState(() =>
    nav.route.name === "library" && nav.route.query != null ? nav.route.query : getLastLibraryQuery(),
  );
  const [sort, setSort] = useSort();
  const list = useTranscriptList();
  const search = useLibrarySearch(query, list.revision);
  const searchRef = useRef<HTMLInputElement>(null);
  const modelName = useModelName();
  useFindShortcut(searchRef);

  const sorted = useMemo(() => (list.items ? sortTranscripts(list.items, sort, locale) : null), [list.items, sort, locale]);

  const { trimmed, forget } = search;
  const open = useCallback(
    (id: string, seekMs?: number) => {
      setPendingFind(id, trimmed);
      nav.go(seekMs == null ? { name: "transcript", id } : { name: "transcript", id, seekMs });
    },
    [nav, trimmed],
  );

  const { remove: removeItem } = list;
  const remove = useCallback(
    async (id: string) => {
      await removeItem(id);
      forget(id);
    },
    [removeItem, forget],
  );

  const searchMode = trimmed.length > 0;
  const total = list.items?.length ?? 0;

  const body = () => {
    if (searchMode) {
      return (
        <SearchResults
          groups={search.groups}
          hits={search.hits}
          terms={search.terms}
          error={search.error}
          pending={search.searching && search.hits == null}
          onOpen={open}
        />
      );
    }
    if (list.loadError) {
      return (
        <div className="empty fade-in">
          <p>{describeError(t, list.loadError)}</p>
          <button type="button" className="btn" onClick={list.load}>
            {t.common.retry}
          </button>
        </div>
      );
    }
    if (sorted == null) return <LibrarySkeleton />;
    if (sorted.length === 0) {
      return (
        <div className="empty library-empty fade-in">
          <Inbox size={36} strokeWidth={1.5} />
          <h2>{t.library.empty}</h2>
          <button type="button" className="btn btn-primary" onClick={() => nav.go({ name: "queue" })}>
            {t.library.goToQueue}
          </button>
        </div>
      );
    }
    return <LibraryList items={sorted} modelName={modelName} onOpen={open} onDelete={remove} />;
  };

  return (
    <div className="library">
      <LibraryHeader total={total}>
        <SearchField inputRef={searchRef} value={query} onChange={setQuery} searching={search.searching} />
        {!searchMode && total > 1 && <SortSwitch value={sort} onChange={setSort} />}
      </LibraryHeader>
      <div className="library-body scroll">{body()}</div>
    </div>
  );
}
