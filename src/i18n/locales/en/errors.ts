const errors = {
  io: "Cannot read or write the file",
  decode: "Cannot extract the audio",
  unsupportedAudio: "This audio format is not supported; install ffmpeg",
  noAudioTrack: "The file has no audio track",
  sourceMissing: "The source file is gone",
  modelMissing: "The model is not installed",
  engine: "Speech recognition failed",
  download: "Download failed",
  checksum: "The downloaded model is damaged",
  canceled: "Canceled",
  notFound: "Not found",
  export: "Export failed",
  other: "Something went wrong",
};

export default errors;
