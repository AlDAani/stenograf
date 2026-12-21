import AVFoundation

enum MicPermission {
  static func status() -> String {
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized: return "granted"
    case .denied: return "denied"
    case .restricted: return "restricted"
    case .notDetermined: return "undetermined"
    @unknown default: return "undetermined"
    }
  }
}

final class Microphone {
  private let engine = AVAudioEngine()
  private let queue: DispatchQueue
  private let onBuffer: (AVAudioPCMBuffer) -> Void

  init(queue: DispatchQueue, onBuffer: @escaping (AVAudioPCMBuffer) -> Void) {
    self.queue = queue
    self.onBuffer = onBuffer
  }

  func start() throws {
    let input = engine.inputNode
    let format = input.outputFormat(forBus: 0)
    guard format.sampleRate > 0, format.channelCount > 0 else {
      throw CaptureError("noMicrophone", "No input device")
    }
    Output.log("microphone: \(Int(format.sampleRate)) Hz, \(format.channelCount) ch")
    let queue = self.queue
    let onBuffer = self.onBuffer
    input.installTap(onBus: 0, bufferSize: 1600, format: format) { buffer, _ in
      guard let mono = monoCopy(buffer) else { return }
      queue.async { onBuffer(mono) }
    }
    engine.prepare()
    do {
      try engine.start()
    } catch {
      input.removeTap(onBus: 0)
      throw CaptureError("micStartFailed", "Microphone failed to start: \(error.localizedDescription)")
    }
  }

  func stop() {
    engine.inputNode.removeTap(onBus: 0)
    engine.stop()
  }
}
