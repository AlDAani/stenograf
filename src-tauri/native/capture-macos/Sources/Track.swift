import AVFoundation

final class Track {
  let writer: WavWriter
  private let resampler = Resampler()
  private var sumSquares: Double = 0
  private var levelFrames = 0
  private(set) var peak: Int16 = 0
  private(set) var receivedFrames = 0

  init(url: URL) throws {
    writer = try WavWriter(url: url)
  }

  func append(_ buffer: AVAudioPCMBuffer, timelineFrame: Int) {
    let samples = resampler.process(buffer)
    guard !samples.isEmpty else { return }
    if timelineFrame - samples.count > writer.frames + Recorder.maxDriftFrames {
      writer.appendSilence(timelineFrame - samples.count - writer.frames)
    }
    writer.append(samples)
    receivedFrames += samples.count
    for s in samples {
      let v = Double(s) / 32768
      sumSquares += v * v
      peak = max(peak, s == Int16.min ? Int16.max : abs(s))
    }
    levelFrames += samples.count
  }

  func padTo(_ frame: Int) {
    writer.appendSilence(frame - writer.frames)
  }

  func takeLevel() -> Double {
    guard levelFrames > 0 else { return 0 }
    let rms = (sumSquares / Double(levelFrames)).squareRoot()
    sumSquares = 0
    levelFrames = 0
    guard rms > 0 else { return 0 }
    let db = 20 * log10(rms)
    return (max(0, min(1, (db + 60) / 60)) * 1000).rounded() / 1000
  }
}
