import { VideoOff } from "lucide-react";
import { useI18n } from "../../../i18n";
import { native } from "../../../lib/api";
import { baseName } from "../../../lib/format";
import { shell } from "../utils/platform";

export function MediaFailed({ sourcePath, video }: { sourcePath: string; video: boolean }) {
  const { t } = useI18n();
  return (
    <div className={`transcript-media transcript-media-failed${video ? " is-video" : ""} fade-in`} role="status">
      <VideoOff size={20} strokeWidth={1.6} aria-hidden />
      <div className="transcript-media-failed-text">
        <div className="transcript-media-failed-title">{t.transcript.cannotPlay}</div>
        <div className="transcript-media-failed-file faint">{baseName(sourcePath)}</div>
      </div>
      <button type="button" className="btn btn-sm" onClick={() => void native.reveal(sourcePath).catch(() => {})}>
        {t.transcript.reveal[shell]}
      </button>
    </div>
  );
}
