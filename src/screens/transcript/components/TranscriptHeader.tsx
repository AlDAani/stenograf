import { FolderOpen } from "lucide-react";
import { useI18n } from "../../../i18n";
import { native } from "../../../lib/api";
import type { ExportFormat, ExportOptions, Transcript } from "../../../lib/types";
import { useCopyTranscript } from "../hooks/useCopyTranscript";
import { shell } from "../utils/platform";
import { BackButton } from "./BackButton";
import { CopyButton } from "./CopyButton";
import { ExportMenu } from "./ExportMenu";
import { TranscriptMeta } from "./TranscriptMeta";

interface Props {
  transcript: Transcript;
  modelName: string;
  words: number;
  exportOptions: ExportOptions;
  defaultFormats: ExportFormat[];
  onBack: () => void;
}

export function TranscriptHeader({ transcript, modelName, words, exportOptions, defaultFormats, onBack }: Props) {
  const { t } = useI18n();
  const copy = useCopyTranscript(transcript.id, exportOptions);
  const reveal = t.transcript.revealSource[shell];
  return (
    <header className="transcript-header" data-tauri-drag-region>
      <BackButton onBack={onBack} />
      <div className="transcript-heading" data-tauri-drag-region>
        <h1 className="transcript-title" title={transcript.title}>
          {transcript.title}
        </h1>
        <TranscriptMeta transcript={transcript} modelName={modelName} words={words} />
      </div>
      <div className="transcript-actions">
        <CopyButton state={copy.state} onCopy={copy.copy} />
        <ExportMenu transcriptId={transcript.id} options={exportOptions} defaultFormats={defaultFormats} />
        <button
          type="button"
          className="btn btn-icon"
          aria-label={reveal}
          title={reveal}
          onClick={() => void native.reveal(transcript.sourcePath).catch(() => {})}
        >
          <FolderOpen size={16} />
        </button>
      </div>
    </header>
  );
}
