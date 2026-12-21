import { useState } from "react";
import type { Sort } from "../utils/sort";

const STORAGE_KEY = "stenograf.library.sort";

function readSort(): Sort {
  try {
    return localStorage.getItem(STORAGE_KEY) === "title" ? "title" : "date";
  } catch {
    return "date";
  }
}

export function useSort(): [Sort, (s: Sort) => void] {
  const [sort, setSort] = useState<Sort>(readSort);
  const change = (s: Sort) => {
    setSort(s);
    try {
      localStorage.setItem(STORAGE_KEY, s);
    } catch {
      return;
    }
  };
  return [sort, change];
}
