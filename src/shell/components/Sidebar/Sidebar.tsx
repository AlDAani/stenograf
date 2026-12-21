import { RecordingPanel } from "../../../features/recording";
import type { Route } from "../../../lib/nav";
import type { QueueState } from "./sections";
import { SidebarBrand } from "./SidebarBrand";
import { SidebarFooter } from "./SidebarFooter";
import { SidebarNav } from "./SidebarNav";
import "./Sidebar.css";

interface Props {
  route: Route;
  onNavigate: (route: Route) => void;
  pendingCount: number;
  queueState: QueueState;
  backend: string | null;
  version: string | null;
  /** Leaves room for the macOS traffic lights. */
  macChrome: boolean;
  shortcutPrefix: string;
}

export function Sidebar({ route, onNavigate, pendingCount, queueState, backend, version, macChrome, shortcutPrefix }: Props) {
  return (
    <aside className="sidebar">
      {macChrome && <div className="sidebar-traffic" data-tauri-drag-region />}
      <SidebarBrand />
      <SidebarNav route={route} onNavigate={onNavigate} pendingCount={pendingCount} shortcutPrefix={shortcutPrefix} />
      <div className="sidebar-spacer" data-tauri-drag-region />
      <RecordingPanel />
      <SidebarFooter
        queueState={queueState}
        backend={backend}
        version={version}
        onOpenUpdates={() => onNavigate({ name: "settings" })}
      />
    </aside>
  );
}
