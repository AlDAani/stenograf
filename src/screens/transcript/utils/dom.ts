export function prefersReducedMotion(): boolean {
  return typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
}

export function rowElement(list: HTMLElement | null, index: number): HTMLElement | null {
  return list?.querySelector<HTMLElement>(`.transcript-row[data-index="${index}"]`) ?? null;
}

export function timeButton(list: HTMLElement | null, index: number): HTMLButtonElement | null {
  return list?.querySelector<HTMLButtonElement>(`.transcript-time[data-index="${index}"]`) ?? null;
}

export function focusTimeButton(list: HTMLElement | null, index: number): void {
  requestAnimationFrame(() => timeButton(list, index)?.focus({ preventScroll: true }));
}
