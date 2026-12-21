import { useEffect, useState } from "react";

import { isTauri, native } from "../../lib/api";

function listenNative(onDrop: (paths: string[]) => void, setDragging: (over: boolean) => void): () => void {
  let unlisten: (() => void) | null = null;
  let disposed = false;
  native
    .onDrop(onDrop, setDragging)
    .then((u) => {
      if (disposed) u();
      else unlisten = u;
    })
    .catch(() => undefined);
  return () => {
    disposed = true;
    unlisten?.();
  };
}

/** HTML5 drag and drop for the browser mock, where dropped files have no real path. */
function listenBrowser(onDrop: (paths: string[]) => void, setDragging: (over: boolean) => void): () => void {
  let depth = 0;
  const hasFiles = (e: DragEvent) => !!e.dataTransfer && [...e.dataTransfer.types].includes("Files");
  const enter = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    depth++;
    setDragging(true);
  };
  const over = (e: DragEvent) => {
    if (hasFiles(e)) e.preventDefault();
  };
  const leave = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    depth = Math.max(0, depth - 1);
    if (depth === 0) setDragging(false);
  };
  const drop = (e: DragEvent) => {
    if (!hasFiles(e)) return;
    e.preventDefault();
    depth = 0;
    setDragging(false);
    const names = [...(e.dataTransfer?.files ?? [])].map((f) => f.name);
    import("../../lib/mock")
      .then((mock) => onDrop(mock.droppedPaths(names)))
      .catch(() => undefined);
  };
  window.addEventListener("dragenter", enter);
  window.addEventListener("dragover", over);
  window.addEventListener("dragleave", leave);
  window.addEventListener("drop", drop);
  return () => {
    window.removeEventListener("dragenter", enter);
    window.removeEventListener("dragover", over);
    window.removeEventListener("dragleave", leave);
    window.removeEventListener("drop", drop);
  };
}

export function useFileDrop(onDrop: (paths: string[]) => void): boolean {
  const [dragging, setDragging] = useState(false);
  useEffect(() => {
    const handle = (paths: string[]) => {
      setDragging(false);
      onDrop(paths);
    };
    return isTauri ? listenNative(handle, setDragging) : listenBrowser(handle, setDragging);
  }, [onDrop]);
  return dragging;
}
