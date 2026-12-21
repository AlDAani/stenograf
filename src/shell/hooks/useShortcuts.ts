import { useEffect } from "react";

import { toast } from "../../components/Toast";
import { SECTIONS } from "../components/Sidebar";
import { describeError, useI18n } from "../../i18n";
import { native } from "../../lib/api";
import type { Route } from "../../lib/nav";
import { IS_MAC } from "../utils";

export function useShortcuts(go: (route: Route) => void, addToQueue: (paths: string[]) => Promise<boolean>): void {
  const { t } = useI18n();
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = IS_MAC ? e.metaKey : e.ctrlKey;
      if (!mod || e.altKey || e.shiftKey) return;
      const section = SECTIONS[Number(e.key) - 1];
      if (section) {
        e.preventDefault();
        go(section.route);
      } else if (e.code === "KeyO") {
        e.preventDefault();
        native
          .pickFiles(t.queue.pickFilesTitle)
          .then(addToQueue)
          .then((added) => added && go({ name: "queue" }))
          .catch((err) => toast(describeError(t, err), "danger"));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [go, addToQueue, t]);
}
