export type Locale = "en" | "ru";

/** The shape a translation must match: same keys, same function signatures, any text. */
export type Widen<T> = T extends string
  ? string
  : T extends (...args: infer A) => string
    ? (...args: A) => string
    : { [K in keyof T]: Widen<T[K]> };
