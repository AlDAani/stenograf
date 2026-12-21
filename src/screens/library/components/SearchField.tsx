import type { RefObject } from "react";
import { LoaderCircle, Search, X } from "lucide-react";
import { useI18n } from "../../../i18n";
import "./SearchField.css";

interface Props {
  inputRef: RefObject<HTMLInputElement | null>;
  value: string;
  onChange: (q: string) => void;
  searching: boolean;
}

export function SearchField({ inputRef, value, onChange, searching }: Props) {
  const { t } = useI18n();
  return (
    <div className="library-search">
      <Search size={15} className="library-search-icon" aria-hidden />
      <input
        ref={inputRef}
        className="input library-search-input"
        type="search"
        placeholder={t.library.searchPlaceholder}
        aria-label={t.library.search}
        value={value}
        spellCheck={false}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape" && value) {
            e.preventDefault();
            onChange("");
          }
        }}
      />
      {searching ? (
        <LoaderCircle size={15} className="library-search-spin" aria-label={t.library.searching} />
      ) : (
        value && (
          <button
            type="button"
            className="btn btn-quiet btn-icon btn-sm library-search-clear"
            aria-label={t.common.clear}
            onClick={() => {
              onChange("");
              inputRef.current?.focus();
            }}
          >
            <X size={14} />
          </button>
        )
      )}
    </div>
  );
}
