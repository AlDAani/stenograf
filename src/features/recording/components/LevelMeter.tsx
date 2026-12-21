interface Props {
  label: string;
  level: number;
  tone: "me" | "them";
}

export function LevelMeter({ label, level, tone }: Props) {
  const pct = Math.round(Math.min(1, Math.max(0, level)) * 100);
  return (
    <div className="rec-meter">
      <span className="rec-meter-label">{label}</span>
      <span className="rec-meter-track" role="meter" aria-label={label} aria-valuenow={pct} aria-valuemin={0} aria-valuemax={100}>
        <span className={`rec-meter-fill rec-meter-${tone}`} style={{ transform: `scaleX(${pct / 100})` }} />
      </span>
    </div>
  );
}
