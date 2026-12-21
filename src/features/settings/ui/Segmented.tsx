import "./settings-ui.css";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
}: {
  value: T;
  options: SegmentOption<T>[];
  onChange: (value: T) => void;
  label: string;
}) {
  const move = (group: HTMLElement, dir: 1 | -1) => {
    const i = options.findIndex((o) => o.value === value);
    const j = (i + dir + options.length) % options.length;
    const next = options[j];
    if (!next) return;
    onChange(next.value);
    const button = group.querySelectorAll("button")[j];
    if (button instanceof HTMLElement) button.focus();
  };
  return (
    <div
      className="segmented settings-segmented"
      role="group"
      aria-label={label}
      onKeyDown={(e) => {
        if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
          e.preventDefault();
          move(e.currentTarget, e.key === "ArrowRight" ? 1 : -1);
        }
      }}
    >
      {options.map((o) => (
        <button key={o.value} type="button" aria-pressed={o.value === value} onClick={() => onChange(o.value)}>
          {o.label}
        </button>
      ))}
    </div>
  );
}
