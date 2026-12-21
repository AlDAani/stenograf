import { memo, useCallback, type RefObject } from "react";
import { useMediaElement } from "../hooks/useMediaElement";
import { isVideoPath, togglePlayback, type MediaStatus } from "../utils/media";
import { MediaFailed } from "./MediaFailed";
import { Transport } from "./Transport";
import "./MediaPane.css";

interface Props {
  sourcePath: string;
  mediaRef: RefObject<HTMLMediaElement | null>;
  onTime: (ms: number) => void;
  onStatus: (s: MediaStatus) => void;
  status: MediaStatus;
}

function toggleFullscreen(el: HTMLVideoElement): void {
  if (document.fullscreenElement) void document.exitFullscreen().catch(() => {});
  else void el.requestFullscreen?.().catch(() => {});
}

export const MediaPane = memo(function MediaPane({ sourcePath, mediaRef, onTime, onStatus, status }: Props) {
  const video = isVideoPath(sourcePath);
  const { src, el, attach } = useMediaElement(sourcePath, mediaRef, onTime, onStatus);

  const toggle = useCallback(() => {
    if (el) togglePlayback(el);
  }, [el]);

  if (status === "failed") return <MediaFailed sourcePath={sourcePath} video={video} />;

  return (
    <div className={`transcript-media${video ? " is-video" : " is-audio"}`}>
      {video ? (
        <div className="transcript-video-frame">
          {src && (
            <video
              ref={attach}
              className="transcript-video"
              src={src}
              preload="metadata"
              playsInline
              onClick={toggle}
              onDoubleClick={(e) => toggleFullscreen(e.currentTarget)}
            />
          )}
          {status === "loading" && <div className="transcript-video-loading" aria-hidden />}
        </div>
      ) : (
        src && <audio ref={attach} src={src} preload="metadata" />
      )}
      <Transport media={el} disabled={status !== "ready"} onToggle={toggle} />
    </div>
  );
});
