import type { RefObject } from "react";
import { ChevronDown, ChevronUp, Search, X } from "lucide-react";
import { useI18n } from "../../../i18n";
import "./FindBar.css";

interface Props {
  inputRef: RefObject<HTMLInputElement | null>;
  query: string;
  onQuery: (q: string) => void;
  active: boolean;
  count: number;
  current: number;
  onStep: (dir: 1 | -1) => void;
}

export function FindBar({ inputRef, query, onQuery, active, count, current, onStep }: Props) {
  const { t, fmt } = useI18n();
  const position = current >= 0 && count > 0 ? t.transcript.matchOf(fmt.number(current + 1), fmt.number(count)) : fmt.number(count);

  return (
    <div className="transcript-findbar">
      <div className="transcript-find">
        <Search size={14} className="transcript-find-icon" aria-hidden />
        <input
          ref={inputRef}
          className="input transcript-find-input"
          type="search"
          placeholder={t.transcript.find}
          aria-label={t.transcript.find}
          value={query}
          spellCheck={false}
          onChange={(e) => onQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              onStep(e.shiftKey ? -1 : 1);
            } else if (e.key === "Escape") {
              e.preventDefault();
              if (query) onQuery("");
              else e.currentTarget.blur();
            }
          }}
        />
        {query && (
          <button
            type="button"
            className="btn btn-quiet btn-icon btn-sm transcript-find-clear"
            aria-label={t.common.clear}
            onClick={() => {
              onQuery("");
              inputRef.current?.focus();
            }}
          >
            <X size={13} />
          </button>
        )}
      </div>
      {active && (
        <>
          <span className={`transcript-find-count tabular${count === 0 ? " is-none" : ""}`} aria-live="polite">
            {position}
          </span>
          <button
            type="button"
            className="btn btn-quiet btn-icon btn-sm"
            aria-label={t.transcript.previousMatch}
            title={t.transcript.previousMatchHint}
            disabled={count === 0}
            onClick={() => onStep(-1)}
          >
            <ChevronUp size={15} />
          </button>
          <button
            type="button"
            className="btn btn-quiet btn-icon btn-sm"
            aria-label={t.transcript.nextMatch}
            title={t.transcript.nextMatchHint}
            disabled={count === 0}
            onClick={() => onStep(1)}
          >
            <ChevronDown size={15} />
          </button>
        </>
      )}
    </div>
  );
}
