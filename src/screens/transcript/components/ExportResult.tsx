import { Check } from "lucide-react";
import { useI18n } from "../../../i18n";
import { native } from "../../../lib/api";
import { baseName } from "../../../lib/format";
import { shell } from "../utils/platform";

export function ExportResult({ paths }: { paths: string[] }) {
  const { t } = useI18n();
  return (
    <div className="transcript-export-result fade-in">
      <ul>
        {paths.map((p) => (
          <li key={p} className="selectable" title={p}>
            <Check size={13} className="transcript-export-ok" aria-hidden />
            <span>{baseName(p)}</span>
          </li>
        ))}
      </ul>
      <button type="button" className="btn btn-sm btn-quiet" onClick={() => void native.reveal(paths[0]).catch(() => {})}>
        {t.transcript.reveal[shell]}
      </button>
    </div>
  );
}
