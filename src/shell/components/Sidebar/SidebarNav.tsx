import { useI18n } from "../../../i18n";
import type { Route } from "../../../lib/nav";
import { SECTIONS, sectionOf } from "./sections";

interface Props {
  route: Route;
  onNavigate: (route: Route) => void;
  pendingCount: number;
  shortcutPrefix: string;
}

export function SidebarNav({ route, onNavigate, pendingCount, shortcutPrefix }: Props) {
  const { t, fmt } = useI18n();
  const current = sectionOf(route);
  return (
    <nav className="sidebar-nav" aria-label={t.shell.sections}>
      {SECTIONS.map(({ id, icon: Icon, route: target }, i) => {
        const active = current === id;
        const label = t.shell.nav[id];
        return (
          <button
            key={id}
            type="button"
            className={`sidebar-item${active ? " is-active" : ""}`}
            aria-current={active ? "page" : undefined}
            title={t.shell.withShortcut(label, `${shortcutPrefix}${i + 1}`)}
            onClick={() => onNavigate(target)}
          >
            <span className="sidebar-item-icon">
              <Icon size={17} />
            </span>
            <span className="sidebar-item-label">{label}</span>
            {id === "queue" && pendingCount > 0 && (
              <span className="sidebar-count tabular" aria-label={t.shell.inProgress(fmt.number(pendingCount))}>
                {pendingCount}
              </span>
            )}
          </button>
        );
      })}
    </nav>
  );
}
