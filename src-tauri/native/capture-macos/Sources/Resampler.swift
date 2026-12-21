import AVFoundation

func monoCopy(_ buffer: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
  let frames = Int(buffer.frameLength)
  let channels = Int(buffer.format.channelCount)
  guard frames > 0, channels > 0, let src = buffer.floatChannelData,
        let format = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: buffer.format.sampleRate, channels: 1, interleaved: false),
        let out = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frames)),
        let dst = out.floatChannelData?[0] else { return nil }
  let scale = 1 / Float(channels)
  if buffer.format.isInterleaved {
    let p = src[0]
    for i in 0..<frames {
      var s: Float = 0
      for c in 0..<channels { s += p[i * channels + c] }
      dst[i] = s * scale
    }
  } else {
    for i in 0..<frames {
      var s: Float = 0
      for c in 0..<channels { s += src[c][i] }
      dst[i] = s * scale
    }
  }
  out.frameLength = AVAudioFrameCount(frames)
  return out
}

final class Resampler {
  private var converter: AVAudioConverter?
  private var inputRate: Double = 0
  private let target = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: Double(WavWriter.sampleRate), channels: 1, interleaved: false)!

  func process(_ mono: AVAudioPCMBuffer) -> [Int16] {
    if converter == nil || inputRate != mono.format.sampleRate {
      converter = AVAudioConverter(from: mono.format, to: target)
      inputRate = mono.format.sampleRate
    }
    guard let converter else { return [] }
    let capacity = AVAudioFrameCount(Double(mono.frameLength) * target.sampleRate / mono.format.sampleRate) + 64
    guard let out = AVAudioPCMBuffer(pcmFormat: target, frameCapacity: capacity) else { return [] }
    var fed = false
    var error: NSError?
    converter.convert(to: out, error: &error) { _, status in
      if fed { status.pointee = .noDataNow; return nil }
      fed = true
      status.pointee = .haveData
      return mono
    }
    guard error == nil, let p = out.floatChannelData?[0] else { return [] }
    return (0..<Int(out.frameLength)).map { Int16(max(-1, min(1, p[$0])) * 32767) }
  }
}
