import type { T } from "../../../i18n";

export function modelDescription(t: T, id: string): string | null {
  const descriptions: Partial<Record<string, string>> = t.models.descriptions;
  return descriptions[id] ?? null;
}
