import { BackButton } from "./BackButton";

const ROWS = Array.from({ length: 8 }, (_, i) => i);

export function TranscriptLoading({ onBack }: { onBack: () => void }) {
  return (
    <div className="transcript" aria-busy="true">
      <header className="transcript-header" data-tauri-drag-region>
        <BackButton onBack={onBack} />
        <div className="transcript-heading">
          <span className="transcript-skeleton-line" style={{ width: 260, height: 16 }} />
          <span className="transcript-skeleton-line" style={{ width: 180 }} />
        </div>
      </header>
      <div className="transcript-skeleton">
        {ROWS.map((i) => (
          <div key={i} className="transcript-skeleton-row" style={{ animationDelay: `${i * 70}ms` }}>
            <span className="transcript-skeleton-line" style={{ width: 44 }} />
            <span className="transcript-skeleton-line" style={{ width: `${55 + ((i * 23) % 40)}%` }} />
          </div>
        ))}
      </div>
    </div>
  );
}
