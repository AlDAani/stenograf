import { useEffect, useState } from "react";

import { api } from "../../../lib/api";

let cache: Promise<Map<string, string>> | null = null;

function loadModelNames(): Promise<Map<string, string>> {
  cache ??= api
    .listModels()
    .then((ms) => new Map(ms.map((m) => [m.info.id, m.info.name])))
    .catch(() => {
      cache = null;
      return new Map<string, string>();
    });
  return cache;
}

export function useModelNames(): Map<string, string> {
  const [names, setNames] = useState<Map<string, string>>(() => new Map());
  useEffect(() => {
    let alive = true;
    loadModelNames().then((m) => alive && setNames(m));
    return () => {
      alive = false;
    };
  }, []);
  return names;
}
