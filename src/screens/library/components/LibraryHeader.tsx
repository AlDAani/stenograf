import type { ReactNode } from "react";
import { useI18n } from "../../../i18n";

export function LibraryHeader({ total, children }: { total: number; children: ReactNode }) {
  const { t, fmt } = useI18n();
  return (
    <header className="library-header" data-tauri-drag-region>
      <div className="library-titlebar" data-tauri-drag-region>
        <h1 data-tauri-drag-region>{t.library.title}</h1>
        {total > 0 && <span className="badge tabular">{fmt.number(total)}</span>}
      </div>
      <div className="library-toolbar">{children}</div>
    </header>
  );
}
