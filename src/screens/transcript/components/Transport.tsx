import type { CSSProperties } from "react";
import { Pause, Play, RotateCcw, RotateCw } from "lucide-react";
import { useI18n } from "../../../i18n";
import { useTransportState } from "../hooks/useTransportState";
import { PLAYBACK_RATES, SKIP_SECONDS, skipBy } from "../utils/media";

interface Props {
  media: HTMLMediaElement | null;
  disabled: boolean;
  onToggle: () => void;
}

export function Transport({ media, disabled, onToggle }: Props) {
  const { t, fmt } = useI18n();
  const { time, setTime, duration, paused, rate, scrubbing } = useTransportState(media);

  const cycleRate = () => {
    if (!media) return;
    const i = PLAYBACK_RATES.indexOf(media.playbackRate);
    media.playbackRate = PLAYBACK_RATES[(i + 1) % PLAYBACK_RATES.length];
  };

  const pct = duration > 0 ? (time / duration) * 100 : 0;

  return (
    <div className="transcript-transport">
      <button
        type="button"
        className="btn btn-quiet btn-icon transcript-play"
        aria-label={paused ? t.transcript.play : t.transcript.pause}
        title={paused ? t.transcript.playHint : t.transcript.pauseHint}
        disabled={disabled}
        onClick={onToggle}
      >
        {paused ? <Play size={17} fill="currentColor" /> : <Pause size={17} fill="currentColor" />}
      </button>
      <button
        type="button"
        className="btn btn-quiet btn-icon btn-sm"
        aria-label={t.transcript.skipBack(SKIP_SECONDS)}
        title={t.transcript.skipBackHint(SKIP_SECONDS)}
        disabled={disabled}
        onClick={() => media && skipBy(media, -SKIP_SECONDS)}
      >
        <RotateCcw size={16} />
      </button>
      <button
        type="button"
        className="btn btn-quiet btn-icon btn-sm"
        aria-label={t.transcript.skipForward(SKIP_SECONDS)}
        title={t.transcript.skipForwardHint(SKIP_SECONDS)}
        disabled={disabled}
        onClick={() => media && skipBy(media, SKIP_SECONDS)}
      >
        <RotateCw size={16} />
      </button>
      <span className="transcript-clock mono">{fmt.clock(time * 1000)}</span>
      <input
        className="transcript-scrubber"
        type="range"
        min={0}
        max={duration || 0}
        step={0.1}
        value={Math.min(time, duration || 0)}
        disabled={disabled || duration === 0}
        aria-label={t.transcript.position}
        aria-valuetext={fmt.clock(time * 1000)}
        style={{ "--transcript-progress": `${pct}%` } as CSSProperties}
        onPointerDown={() => (scrubbing.current = true)}
        onPointerUp={() => (scrubbing.current = false)}
        onChange={(e) => {
          const v = Number(e.target.value);
          setTime(v);
          if (media) media.currentTime = v;
        }}
      />
      <span className="transcript-clock mono faint">{fmt.clock(duration * 1000)}</span>
      <button
        type="button"
        className="btn btn-quiet btn-sm transcript-rate mono"
        aria-label={t.transcript.speed}
        title={t.transcript.speed}
        disabled={disabled}
        onClick={cycleRate}
      >
        {t.transcript.rate(fmt.number(rate))}
      </button>
    </div>
  );
}
