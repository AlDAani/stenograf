import { FileText } from "lucide-react";
import { useI18n } from "../../../i18n";
import { Highlighted } from "../../transcript/components/Highlighted";
import { findRanges, snippet } from "../../transcript/utils/textMatch";
import type { HitGroup } from "../utils/hits";

interface Props {
  group: HitGroup;
  terms: string[];
  onOpen: (id: string, seekMs?: number) => void;
}

export function HitGroupCard({ group, terms, onOpen }: Props) {
  const { fmt } = useI18n();
  return (
    <section className="library-group card">
      <button type="button" className="library-group-head" onClick={() => onOpen(group.id)}>
        <FileText size={15} strokeWidth={1.75} aria-hidden />
        <span className="library-group-title">
          <Highlighted text={group.title} ranges={findRanges(group.title, terms)} />
        </span>
        <span className="badge tabular">{fmt.number(group.hits.length)}</span>
      </button>
      <ul className="library-hits">
        {group.hits.map((h) => {
          const s = snippet(h.text, findRanges(h.text, terms));
          return (
            <li key={h.segmentIndex}>
              <button type="button" className="library-hit" onClick={() => onOpen(group.id, h.startMs)}>
                <span className="library-hit-time mono">{fmt.clock(h.startMs)}</span>
                <span className="library-hit-text">
                  <Highlighted text={s.text} ranges={s.ranges} />
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
