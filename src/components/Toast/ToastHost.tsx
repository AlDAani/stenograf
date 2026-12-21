import { X } from "lucide-react";
import { useSyncExternalStore } from "react";

import { useI18n } from "../../i18n";
import { dismissToast, getToasts, subscribeToasts } from "./toastStore";
import "./Toast.css";

export function ToastHost() {
  const { t } = useI18n();
  const list = useSyncExternalStore(subscribeToasts, getToasts, getToasts);
  return (
    <div className="toasts" role="status" aria-live="polite">
      {list.map((item) => (
        <div key={item.id} className={`toast toast-${item.tone}`}>
          <span className="toast-dot" aria-hidden />
          <span className="toast-text selectable">{item.text}</span>
          <button type="button" className="btn btn-quiet btn-icon btn-sm" aria-label={t.common.close} onClick={() => dismissToast(item.id)}>
            <X size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
