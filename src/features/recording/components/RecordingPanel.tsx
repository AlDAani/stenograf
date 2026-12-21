import { describeError, useI18n } from "../../../i18n";
import { useElapsed } from "../hooks/useElapsed";
import { useRecording } from "../hooks/useRecording";
import { clock } from "../utils";
import { LevelMeter } from "./LevelMeter";
import "./RecordingPanel.css";

export function RecordingPanel() {
  const { t } = useI18n();
  const { snap, error, start, stop, dismiss } = useRecording();
  const elapsed = useElapsed(snap.status === "recording" ? snap.startedAt : null);
  const r = t.recording;

  if (error) {
    return (
      <div className="rec-panel rec-error" role="alert">
        <span className="rec-title">{r.failed}</span>
        <span className="rec-detail">{describeError(t, error)}</span>
        <button type="button" className="rec-link" onClick={dismiss}>{r.dismiss}</button>
      </div>
    );
  }

  if (snap.status === "recording") {
    return (
      <div className="rec-panel">
        <div className="rec-head">
          <span className="rec-dot" aria-hidden />
          <span className="rec-title">{r.recording}</span>
          <span className="rec-time">{clock(elapsed)}</span>
        </div>
        <LevelMeter label={r.me} level={snap.me} tone="me" />
        <LevelMeter label={r.them} level={snap.them} tone="them" />
        <button type="button" className="rec-stop" onClick={stop}>{r.stop}</button>
      </div>
    );
  }

  if (snap.status === "processing") {
    return (
      <div className="rec-panel">
        <span className="rec-title">{r.processing}</span>
        <span className="rec-meter-track">
          <span className="rec-meter-fill rec-meter-me" style={{ transform: `scaleX(${snap.progress})` }} />
        </span>
      </div>
    );
  }

  return (
    <button type="button" className="rec-start" onClick={start}>
      <span className="rec-dot" aria-hidden />
      {r.record}
    </button>
  );
}
