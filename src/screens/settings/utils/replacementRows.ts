import type { Replacement } from "../../../lib/types";

export interface EditorRow extends Replacement {
  key: number;
  touched: boolean;
}

let nextKey = 1;

export const toRow = (r: Replacement): EditorRow => ({ ...r, key: nextKey++, touched: false });

export const emptyRow = (): EditorRow => toRow({ from: "", to: "", wholeWord: true, caseSensitive: false });

export const isValid = (r: Replacement) => r.from.trim().length > 0;

export const strip = ({ from, to, wholeWord, caseSensitive }: EditorRow): Replacement => ({
  from,
  to,
  wholeWord,
  caseSensitive,
});
