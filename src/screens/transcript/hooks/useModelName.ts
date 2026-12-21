import { useEffect, useState } from "react";
import { api } from "../../../lib/api";

let names: Map<string, string> | null = null;
let loading: Promise<Map<string, string>> | null = null;

function loadNames(): Promise<Map<string, string>> {
  if (!loading) {
    loading = api
      .listModels()
      .then((list) => {
        names = new Map(list.map((m) => [m.info.id, m.info.name]));
        return names;
      })
      .catch(() => {
        loading = null;
        return new Map<string, string>();
      });
  }
  return loading;
}

/** Model name by id; the id itself until the list loads or if it fails. */
export function useModelName(): (id: string) => string {
  const [map, setMap] = useState<Map<string, string> | null>(names);
  useEffect(() => {
    if (map) return;
    let alive = true;
    loadNames().then((m) => {
      if (alive) setMap(m);
    });
    return () => {
      alive = false;
    };
  }, [map]);
  return (id: string) => map?.get(id) ?? id;
}
