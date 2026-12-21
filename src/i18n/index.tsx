import { createContext, useContext, useMemo, type ReactNode } from "react";

import type { ErrorInfo, UiLanguage } from "../lib/types";
import { createFormat, type Format } from "./format";
import en, { type Dict } from "./locales/en";
import ru from "./locales/ru";
import type { Locale, Widen } from "./types";

export type { Locale } from "./types";
export type T = Widen<Dict>;

const DICTS: Record<Locale, T> = { en, ru };

export function resolveLocale(setting: UiLanguage | undefined): Locale {
  if (setting === "ru" || setting === "en") return setting;
  const tags = typeof navigator === "undefined" ? [] : navigator.languages ?? [navigator.language];
  return tags.some((tag) => tag?.toLowerCase().startsWith("ru")) ? "ru" : "en";
}

interface I18n {
  locale: Locale;
  t: T;
  fmt: Format;
}

const I18nContext = createContext<I18n>({ locale: "en", t: en, fmt: createFormat("en") });

export function I18nProvider({ language, children }: { language: UiLanguage | undefined; children: ReactNode }) {
  const locale = resolveLocale(language);
  const value = useMemo<I18n>(() => ({ locale, t: DICTS[locale], fmt: createFormat(locale) }), [locale]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18n {
  return useContext(I18nContext);
}

/** "Cannot extract the audio: AC-3" from a backend error. */
export function describeError(t: T, error: ErrorInfo | unknown): string {
  const info = toErrorInfo(error);
  const base = t.errors[info.code] ?? t.errors.other;
  return info.detail ? `${base}: ${info.detail}` : base;
}

export function toErrorInfo(error: ErrorInfo | unknown): ErrorInfo {
  if (error && typeof error === "object" && "code" in error) return error as ErrorInfo;
  return { code: "other", detail: error == null ? null : String(error) };
}
