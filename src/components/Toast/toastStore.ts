export type ToastTone = "info" | "success" | "danger";

export interface ToastItem {
  id: number;
  text: string;
  tone: ToastTone;
}

let items: ToastItem[] = [];
let nextId = 1;
const listeners = new Set<() => void>();

function publish(next: ToastItem[]): void {
  items = next;
  for (const l of listeners) l();
}

export function dismissToast(id: number): void {
  publish(items.filter((t) => t.id !== id));
}

/** Shows a notice for a few seconds, errors longer. A text already on screen is not repeated. */
export function toast(text: string, tone: ToastTone = "info"): void {
  if (items.some((t) => t.text === text)) return;
  const id = nextId++;
  publish([...items.slice(-2), { id, text, tone }]);
  setTimeout(() => dismissToast(id), tone === "danger" ? 7000 : 3500);
}

export function subscribeToasts(l: () => void): () => void {
  listeners.add(l);
  return () => listeners.delete(l);
}

export const getToasts = () => items;
