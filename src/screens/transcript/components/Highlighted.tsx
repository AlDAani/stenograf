import { Fragment, type ReactNode } from "react";
import type { Range } from "../utils/textMatch";

interface Props {
  text: string;
  ranges: readonly Range[] | undefined;
  current?: number;
}

export function Highlighted({ text, ranges, current = -1 }: Props): ReactNode {
  if (!ranges || ranges.length === 0) return text;
  const parts: ReactNode[] = [];
  let pos = 0;
  ranges.forEach(([a, b], k) => {
    if (a > pos) parts.push(<Fragment key={`t${k}`}>{text.slice(pos, a)}</Fragment>);
    parts.push(
      <mark key={`m${k}`} className={k === current ? "match-current" : undefined}>
        {text.slice(a, b)}
      </mark>,
    );
    pos = b;
  });
  if (pos < text.length) parts.push(<Fragment key="tail">{text.slice(pos)}</Fragment>);
  return parts;
}
