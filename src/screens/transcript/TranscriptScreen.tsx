import { useMemo, useRef } from "react";
import { FileText } from "lucide-react";
import { useI18n } from "../../i18n";
import type { ScreenProps } from "../../lib/nav";
import { FindBar } from "./components/FindBar";
import { MediaPane } from "./components/MediaPane";
import { SegmentList } from "./components/SegmentList";
import { TranscriptHeader } from "./components/TranscriptHeader";
import { TranscriptLoadError } from "./components/TranscriptLoadError";
import { TranscriptLoading } from "./components/TranscriptLoading";
import { useFind } from "./hooks/useFind";
import { useFindShortcut } from "./hooks/useFindShortcut";
import { useFollowPlayback } from "./hooks/useFollowPlayback";
import { useListScroll } from "./hooks/useListScroll";
import { useModelName } from "./hooks/useModelName";
import { usePlaybackKeys } from "./hooks/usePlaybackKeys";
import { usePlaybackSync } from "./hooks/usePlaybackSync";
import { useSegmentEditing } from "./hooks/useSegmentEditing";
import { useTranscript } from "./hooks/useTranscript";
import { getLastLibraryQuery } from "./utils/handoff";
import { isVideoPath } from "./utils/media";
import { EMPTY_SEGMENTS } from "./utils/segments";
import { countWords } from "./utils/textMatch";
import "./TranscriptScreen.css";

type Props = ScreenProps & { id: string; seekMs?: number };

export default function TranscriptScreen({ nav, id, seekMs }: Props) {
  const { t } = useI18n();
  const { transcript, setTranscript, loadError, settings, exportOptions } = useTranscript(id);
  const segments = transcript?.segments ?? EMPTY_SEGMENTS;
  const words = useMemo(() => countWords(segments.map((s) => s.text)), [segments]);
  const modelName = useModelName();

  const listRef = useRef<HTMLDivElement | null>(null);
  const findRef = useRef<HTMLInputElement>(null);
  const scroll = useListScroll(listRef);
  const editing = useSegmentEditing(id, listRef, setTranscript);
  const playback = usePlaybackSync({ segments, loaded: transcript != null, seekMs, scroll });
  const anchor = playback.activeIndex >= 0 ? playback.activeIndex : playback.focusIndex;
  const find = useFind(id, segments, anchor, scroll);

  useFollowPlayback(playback.activeIndex, listRef, scroll, editing.isEditing);
  usePlaybackKeys({ togglePlay: playback.togglePlay, skip: playback.skip, isEditing: editing.isEditing });
  useFindShortcut(findRef);

  const goBack = () => {
    const query = getLastLibraryQuery();
    nav.go(query ? { name: "library", query } : { name: "library" });
  };

  if (loadError) return <TranscriptLoadError error={loadError} onBack={goBack} />;
  if (!transcript) return <TranscriptLoading onBack={goBack} />;

  const sideBySide = isVideoPath(transcript.sourcePath) && playback.mediaStatus !== "failed";

  return (
    <div className="transcript">
      <TranscriptHeader
        transcript={transcript}
        modelName={modelName(transcript.modelId)}
        words={words}
        exportOptions={exportOptions}
        defaultFormats={settings?.autoExport ?? []}
        onBack={goBack}
      />
      <div className={`transcript-body${sideBySide ? " has-video" : ""}`}>
        <MediaPane
          sourcePath={transcript.sourcePath}
          mediaRef={playback.mediaRef}
          onTime={playback.onTime}
          onStatus={playback.onMediaStatus}
          status={playback.mediaStatus}
        />
        <div className="transcript-main">
          <FindBar
            inputRef={findRef}
            query={find.query}
            onQuery={find.setQuery}
            active={find.active}
            count={find.count}
            current={find.current}
            onStep={find.go}
          />
          {segments.length === 0 ? (
            <div className="empty transcript-state fade-in">
              <FileText size={32} strokeWidth={1.5} />
              <h2>{t.transcript.noSpeech}</h2>
            </div>
          ) : (
            <SegmentList
              segments={segments}
              activeIndex={playback.activeIndex}
              focusIndex={playback.focusIndex}
              flashIndex={playback.flashIndex}
              matchMap={find.matchMap}
              current={find.currentMatch}
              edit={editing.edit}
              listRef={listRef}
              onUserScroll={scroll.markUserScroll}
              onSeek={playback.seekTo}
              onStartEdit={editing.start}
              onSave={editing.save}
              onCancelEdit={editing.cancel}
              onFocusIndex={playback.setFocusIndex}
            />
          )}
        </div>
      </div>
    </div>
  );
}
