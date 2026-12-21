import { useI18n } from "../../../i18n";

export function SidebarBrand() {
  const { t } = useI18n();
  return (
    <div className="sidebar-brand" data-tauri-drag-region>
      <span className="sidebar-mark" aria-hidden>
        <svg viewBox="0 0 20 20" width="14" height="14">
          <g stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" fill="none">
            <path d="M3.5 8.5v3M6 6.5v7M8.5 5.5v9M11 7.5v5" />
            <path d="M13.8 7h2.7M13.8 10h1.8M13.8 13h2.7" opacity="0.9" />
          </g>
        </svg>
      </span>
      <span className="sidebar-name" data-tauri-drag-region>
        {t.shell.appName}
      </span>
    </div>
  );
}
