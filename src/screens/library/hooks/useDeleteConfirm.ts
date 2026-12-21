import { useEffect, useRef, useState } from "react";
import { toErrorInfo } from "../../../i18n";
import type { ErrorInfo } from "../../../lib/types";

export function useDeleteConfirm(onDelete: () => Promise<void>) {
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<ErrorInfo | null>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);
  const trashRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (confirming) cancelRef.current?.focus();
  }, [confirming]);

  const ask = () => setConfirming(true);

  const cancel = () => {
    setConfirming(false);
    setError(null);
    // Back to the trash button so keyboard users keep their place.
    requestAnimationFrame(() => trashRef.current?.focus());
  };

  const confirm = async () => {
    setBusy(true);
    setError(null);
    try {
      await onDelete();
    } catch (e) {
      setError(toErrorInfo(e));
      setBusy(false);
    }
  };

  return { confirming, busy, error, cancelRef, trashRef, ask, cancel, confirm };
}

export type DeleteConfirm = ReturnType<typeof useDeleteConfirm>;
