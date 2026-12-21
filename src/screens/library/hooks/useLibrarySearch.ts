import { useCallback, useEffect, useMemo, useState } from "react";
import { toErrorInfo } from "../../../i18n";
import { api } from "../../../lib/api";
import type { ErrorInfo, SearchHit } from "../../../lib/types";
import { setLastLibraryQuery } from "../../transcript/utils/handoff";
import { termsOf } from "../../transcript/utils/textMatch";
import { groupHits } from "../utils/hits";

export const SEARCH_LIMIT = 200;
const DEBOUNCE_MS = 220;

/** Debounced full-text search; results for an outdated query are dropped. `revision` re-runs it. */
export function useLibrarySearch(query: string, revision: number) {
  const [hits, setHits] = useState<SearchHit[] | null>(null);
  const [searching, setSearching] = useState(false);
  const [error, setError] = useState<ErrorInfo | null>(null);
  const trimmed = query.trim();

  useEffect(() => {
    setLastLibraryQuery(trimmed);
    if (!trimmed) {
      setHits(null);
      setSearching(false);
      setError(null);
      return;
    }
    setSearching(true);
    let alive = true;
    const timer = window.setTimeout(() => {
      api
        .search(trimmed, SEARCH_LIMIT)
        .then((h) => {
          if (!alive) return;
          setHits(h);
          setError(null);
        })
        .catch((e) => {
          if (alive) setError(toErrorInfo(e));
        })
        .finally(() => {
          if (alive) setSearching(false);
        });
    }, DEBOUNCE_MS);
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [trimmed, revision]);

  const groups = useMemo(() => (hits ? groupHits(hits) : []), [hits]);
  const terms = useMemo(() => termsOf(trimmed), [trimmed]);

  const forget = useCallback((id: string) => {
    setHits((prev) => (prev ? prev.filter((h) => h.transcriptId !== id) : prev));
  }, []);

  return { trimmed, hits, groups, terms, searching, error, forget };
}
