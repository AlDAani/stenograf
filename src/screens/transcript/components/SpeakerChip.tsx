import { useI18n } from "../../../i18n";
import "./SpeakerChip.css";

export function SpeakerChip({ speaker }: { speaker: string }) {
  const { t } = useI18n();
  const s = t.transcript.speakers;
  const n = speaker.startsWith("them:") ? Number(speaker.slice(5)) : NaN;
  const label = speaker === "me" ? s.me : Number.isFinite(n) ? s.numbered(n) : s.them;
  const tone = speaker === "me" ? "me" : Number.isFinite(n) ? `n${((n - 1) % 4 + 4) % 4}` : "them";
  return <span className={`speaker-chip speaker-${tone}`}>{label}</span>;
}
