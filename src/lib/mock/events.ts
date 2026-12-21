import { clone } from "./util";

type Handler = (payload: unknown) => void;

const handlers = new Map<string, Set<Handler>>();

export function listen<T>(event: string, handler: (payload: T) => void): Promise<() => void> {
  let set = handlers.get(event);
  if (!set) {
    set = new Set();
    handlers.set(event, set);
  }
  // A fresh wrapper per subscription: React StrictMode subscribes the same
  // function twice, and a shared entry would be removed by the first cleanup.
  const h: Handler = (payload) => handler(payload as T);
  set.add(h);
  return Promise.resolve(() => {
    handlers.get(event)?.delete(h);
  });
}

/** Delivered asynchronously, like Tauri IPC events. */
export function emit(event: string, payload: unknown): void {
  const set = handlers.get(event);
  if (!set || set.size === 0) return;
  const data = clone(payload);
  setTimeout(() => {
    for (const h of [...set]) h(clone(data));
  }, 0);
}
