import type { Locale } from "./types";

type Forms = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };

const rules: Record<Locale, Intl.PluralRules> = {
  en: new Intl.PluralRules("en"),
  ru: new Intl.PluralRules("ru"),
};

export function plural(locale: Locale, n: number, forms: Forms): string {
  return forms[rules[locale].select(n)] ?? forms.other;
}

export const en = (n: number, forms: Forms) => plural("en", n, forms);
export const ru = (n: number, forms: Forms) => plural("ru", n, forms);
