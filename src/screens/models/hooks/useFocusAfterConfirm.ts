import { useEffect, useRef, type RefObject } from "react";

/**
 * Closing the confirm unmounts the focused button. Focus goes back to the
 * card's delete button, or after a delete to its first action, unless it
 * already moved somewhere on purpose (the first-run card's autofocus).
 */
export function useFocusAfterConfirm(
  confirming: boolean,
  cardRef: RefObject<HTMLElement | null>,
  deleteRef: RefObject<HTMLButtonElement | null>,
): void {
  const wasConfirming = useRef(false);
  useEffect(() => {
    if (wasConfirming.current && !confirming) {
      const focused = document.activeElement;
      const lost = !focused || focused === document.body || (cardRef.current?.contains(focused) ?? false);
      if (lost) {
        const target =
          deleteRef.current ??
          cardRef.current?.querySelector<HTMLButtonElement>(".models-card-actions button:not(:disabled)");
        target?.focus();
      }
    }
    wasConfirming.current = confirming;
  }, [confirming, cardRef, deleteRef]);
}
