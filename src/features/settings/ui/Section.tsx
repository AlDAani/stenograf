import { useId, type ReactNode } from "react";

import "./settings-ui.css";

export function Section({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section className="settings-section" aria-labelledby={id}>
      <h2 id={id} className="settings-section-title">
        {title}
      </h2>
      <div className="card settings-card">{children}</div>
    </section>
  );
}
