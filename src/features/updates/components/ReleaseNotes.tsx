import { useMemo } from "react";

import { parseNotes } from "../utils/notes";

export function ReleaseNotes({ source }: { source: string }) {
  const blocks = useMemo(() => parseNotes(source), [source]);
  return (
    <div className="updates-notes selectable">
      {blocks.map((block, i) => {
        if (block.kind === "list") {
          return (
            <ul key={i}>
              {block.items.map((item, j) => (
                <li key={j}>{item}</li>
              ))}
            </ul>
          );
        }
        if (block.kind === "heading") return <h4 key={i}>{block.text}</h4>;
        return <p key={i}>{block.text}</p>;
      })}
    </div>
  );
}
