import { useCallback, useMemo, useState, type ReactNode } from "react";

import { DropOverlay } from "../components/DropOverlay";
import { Sidebar } from "./components/Sidebar";
import { ToastHost } from "../components/Toast";
import type { Nav, Route } from "../lib/nav";
import { useAddToQueue } from "../features/queue";
import { useAppInfo } from "../features/app-info";
import { useFileDrop } from "./hooks/useFileDrop";
import { useQueueStatus } from "./hooks/useQueueStatus";
import { useShortcuts } from "./hooks/useShortcuts";
import { IS_MAC, releaseScreenFocus, routeKey, SHORTCUT_PREFIX } from "./utils";
import "./AppShell.css";

export type RenderScreen = (nav: Nav) => ReactNode;

export function AppShell({ renderScreen }: { renderScreen: RenderScreen }) {
  const [route, setRoute] = useState<Route>({ name: "queue" });
  const info = useAppInfo();
  const { pendingCount, queueState } = useQueueStatus();
  const addToQueue = useAddToQueue();

  // Every route change goes through here so the leaving screen's blur-to-save editors commit first.
  const go = useCallback((next: Route) => {
    releaseScreenFocus();
    setRoute(next);
  }, []);
  const nav = useMemo<Nav>(() => ({ route, go }), [route, go]);

  const onDrop = useCallback(
    async (paths: string[]) => {
      if (await addToQueue(paths)) go({ name: "queue" });
    },
    [addToQueue, go],
  );
  const dragging = useFileDrop(onDrop);
  useShortcuts(go, addToQueue);

  return (
    <div className="app">
      <Sidebar
        route={route}
        onNavigate={go}
        pendingCount={pendingCount}
        queueState={queueState}
        backend={info?.backend ?? null}
        version={info?.version ?? null}
        macChrome={IS_MAC}
        shortcutPrefix={SHORTCUT_PREFIX}
      />
      <main className="app-main">
        <div className="app-screen fade-in" key={routeKey(route)}>
          {renderScreen(nav)}
        </div>
      </main>
      <DropOverlay visible={dragging} />
      <ToastHost />
    </div>
  );
}
