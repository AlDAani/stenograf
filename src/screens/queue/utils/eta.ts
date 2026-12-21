import type { T } from "../../../i18n";
import type { Format } from "../../../i18n/format";

export function formatEta(ms: number, t: T, fmt: Format): string {
  if (ms < 60_000) return t.queue.underMinute;
  return fmt.duration(Math.ceil(ms / 60_000) * 60_000);
}
