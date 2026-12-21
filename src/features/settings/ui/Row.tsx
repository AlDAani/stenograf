import type { ReactNode } from "react";

import "./settings-ui.css";

export function Row({
  label,
  htmlFor,
  children,
  stacked = false,
}: {
  label?: ReactNode;
  htmlFor?: string;
  children: ReactNode;
  stacked?: boolean;
}) {
  return (
    <div className={`settings-row${stacked ? " settings-row-stacked" : ""}`}>
      {label !== undefined &&
        (htmlFor ? (
          <label className="settings-row-label" htmlFor={htmlFor}>
            {label}
          </label>
        ) : (
          <div className="settings-row-label">{label}</div>
        ))}
      <div className="settings-row-control">{children}</div>
    </div>
  );
}
