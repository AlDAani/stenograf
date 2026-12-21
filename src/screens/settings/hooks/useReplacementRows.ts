import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from "react";

import type { Replacement } from "../../../lib/types";
import { emptyRow, isValid, strip, toRow, type EditorRow } from "../utils/replacementRows";

const fromInput = (table: HTMLElement | null, key: number) =>
  table?.querySelector<HTMLInputElement>(`[data-from-key="${key}"]`) ?? null;

/**
 * The table owns its rows (stable keys, touched flags) and reports only valid
 * rows upward, so a row with an empty "from" is shown with an error and never saved.
 */
export function useReplacementRows(
  initial: Replacement[],
  onChange: (valid: Replacement[]) => void,
  tableRef: RefObject<HTMLDivElement | null>,
) {
  const [rows, setRows] = useState<EditorRow[]>(() => initial.map(toRow));
  const focusKey = useRef<number | null>(null);

  useEffect(() => {
    if (focusKey.current === null) return;
    const el = fromInput(tableRef.current, focusKey.current);
    focusKey.current = null;
    el?.focus();
  }, [rows, tableRef]);

  const commit = (next: EditorRow[]) => {
    setRows(next);
    onChange(next.filter(isValid).map(strip));
  };

  const patch = (key: number, p: Partial<EditorRow>) => commit(rows.map((r) => (r.key === key ? { ...r, ...p } : r)));

  const add = () => {
    const row = emptyRow();
    focusKey.current = row.key;
    commit([...rows.map((r) => (isValid(r) ? r : { ...r, touched: true })), row]);
  };

  // Touching changes no data, so nothing is reported upward.
  const touch = (key: number) => setRows((prev) => prev.map((r) => (r.key === key ? { ...r, touched: true } : r)));

  const remove = (key: number) => commit(rows.filter((r) => r.key !== key));

  // Enter on an invalid row marks it instead of adding another, so holding Enter cannot pile up empty rows.
  const onEnter = (e: KeyboardEvent<HTMLInputElement>, row: EditorRow) => {
    if (e.key !== "Enter") return;
    e.preventDefault();
    if (isValid(row)) {
      add();
      return;
    }
    touch(row.key);
    fromInput(tableRef.current, row.key)?.focus();
  };

  const invalidCount = rows.filter((r) => r.touched && !isValid(r)).length;

  return { rows, patch, add, touch, remove, onEnter, invalidCount };
}
