import { ArrowLeft } from "lucide-react";
import { useI18n } from "../../../i18n";

export function BackButton({ onBack }: { onBack: () => void }) {
  const { t } = useI18n();
  return (
    <button type="button" className="btn btn-quiet btn-icon" aria-label={t.transcript.back} title={t.transcript.back} onClick={onBack}>
      <ArrowLeft size={17} />
    </button>
  );
}
