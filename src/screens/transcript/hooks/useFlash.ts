import { useCallback, useEffect, useRef, useState } from "react";

const FLASH_MS = 1400;

export function useFlash(): [number, (index: number) => void] {
  const [index, setIndex] = useState(-1);
  const timer = useRef<number | undefined>(undefined);

  const flash = useCallback((i: number) => {
    setIndex(i);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setIndex(-1), FLASH_MS);
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  return [index, flash];
}
