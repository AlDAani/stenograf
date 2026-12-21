import { useI18n } from "../../../i18n";
import type { Transcript } from "../../../lib/types";

interface Props {
  transcript: Transcript;
  modelName: string;
  words: number;
}

export function TranscriptMeta({ transcript, modelName, words }: Props) {
  const { t, fmt } = useI18n();
  return (
    <div className="transcript-meta tabular">
      <span>{fmt.duration(transcript.durationMs)}</span>
      <span>{modelName}</span>
      <span>{fmt.date(transcript.createdAt)}</span>
      <span>{t.common.words(words, fmt.number(words))}</span>
      {transcript.edited && <span className="transcript-edited">{t.transcript.edited}</span>}
    </div>
  );
}
