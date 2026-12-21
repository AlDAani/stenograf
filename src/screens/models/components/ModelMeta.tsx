import { HardDrive } from "lucide-react";

import { useI18n } from "../../../i18n";
import type { ModelInfo } from "../../../lib/types";
import { LanguageChips } from "./LanguageChips";

export function ModelMeta({ info }: { info: ModelInfo }) {
  const { fmt } = useI18n();
  return (
    <div className="models-card-meta">
      <LanguageChips languages={info.languages} />
      <span className="models-size tabular">
        <HardDrive size={13} aria-hidden />
        {fmt.bytes(info.sizeBytes)}
      </span>
    </div>
  );
}
