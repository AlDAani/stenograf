import type { Locale } from "./types";

const UNITS: Record<Locale, { bytes: string[]; perSecond: string; hours: string; minutes: string; seconds: string; today: string; yesterday: string }> = {
  en: { bytes: ["B", "KB", "MB", "GB", "TB"], perSecond: "/s", hours: "h", minutes: "min", seconds: "s", today: "today", yesterday: "yesterday" },
  ru: { bytes: ["Б", "КБ", "МБ", "ГБ", "ТБ"], perSecond: "/с", hours: "ч", minutes: "мин", seconds: "с", today: "сегодня", yesterday: "вчера" },
};

const TAG: Record<Locale, string> = { en: "en-US", ru: "ru-RU" };

export interface Format {
  /** "05:07", or "1:05:07" from an hour. */
  clock(ms: number): string;
  /** "1 h 05 min", "17 min", "45 s". */
  duration(ms: number): string;
  bytes(bytes: number): string;
  speed(bytesPerSecond: number): string;
  /** Unix seconds to "today, 14:05", "yesterday, 09:12", "3 Dec, 18:40" or "3 Dec 2025". */
  date(secs: number): string;
  number(n: number): string;
}

export function createFormat(locale: Locale): Format {
  const u = UNITS[locale];
  const tag = TAG[locale];
  const decimal = (v: number, digits: number) =>
    v.toLocaleString(tag, { minimumFractionDigits: digits, maximumFractionDigits: digits });

  const clock = (ms: number) => {
    const total = Math.max(0, Math.floor(ms / 1000));
    const h = Math.floor(total / 3600);
    const mm = String(Math.floor((total % 3600) / 60)).padStart(2, "0");
    const ss = String(total % 60).padStart(2, "0");
    return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
  };

  const duration = (ms: number) => {
    const total = Math.round(ms / 1000);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    if (h > 0) return `${h} ${u.hours} ${String(m).padStart(2, "0")} ${u.minutes}`;
    if (m > 0) return `${m} ${u.minutes}`;
    return `${total} ${u.seconds}`;
  };

  const bytes = (n: number) => {
    if (n < 1024) return `${n} ${u.bytes[0]}`;
    let v = n / 1024;
    let i = 1;
    while (v >= 1024 && i < u.bytes.length - 1) {
      v /= 1024;
      i++;
    }
    return `${decimal(v, v >= 100 || i < 3 ? 0 : 1)} ${u.bytes[i]}`;
  };

  const date = (secs: number) => {
    const d = new Date(secs * 1000);
    const now = new Date();
    const time = d.toLocaleTimeString(tag, { hour: "2-digit", minute: "2-digit" });
    const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const days = Math.round((day(now) - day(d)) / 86_400_000);
    if (days === 0) return `${u.today}, ${time}`;
    if (days === 1) return `${u.yesterday}, ${time}`;
    const sameYear = d.getFullYear() === now.getFullYear();
    const text = d
      .toLocaleDateString(tag, { day: "numeric", month: "short", ...(sameYear ? {} : { year: "numeric" }) })
      .replace(".", "");
    return sameYear ? `${text}, ${time}` : text;
  };

  return {
    clock,
    duration,
    bytes,
    speed: (bps) => `${bytes(bps)}${u.perSecond}`,
    date,
    number: (n) => n.toLocaleString(tag),
  };
}
