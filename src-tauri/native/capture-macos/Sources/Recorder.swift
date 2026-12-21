import AVFoundation

final class Recorder {
  static let maxDriftFrames = Int(WavWriter.sampleRate) / 5
  private static let starvedFrames = Int(WavWriter.sampleRate) / 2
  private static let silenceCheckSeconds = 3.0

  private let queue = DispatchQueue(label: "app.stenograf.capture.work")
  private let me: Track
  private let them: Track
  private var tap: SystemAudioTap?
  private var mic: Microphone?
  private var startTime = Date()
  private var timer: DispatchSourceTimer?
  private var ticks = 0
  private var silenceChecked = false
  private var stopping = false
  private let maxSeconds: Double?
  private let useMic: Bool

  init(directory: URL, maxSeconds: Double?, useMic: Bool) throws {
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    me = try Track(url: directory.appendingPathComponent("me.wav"))
    them = try Track(url: directory.appendingPathComponent("them.wav"))
    self.maxSeconds = maxSeconds
    self.useMic = useMic
  }

  func start() {
    queue.sync {
      startTime = Date()
      let systemTap = SystemAudioTap(queue: queue) { [unowned self] in them.append($0, timelineFrame: nowFrame()) }
      do {
        try systemTap.start()
        tap = systemTap
      } catch let e as CaptureError {
        Output.warning(e.code, e.message)
      } catch {
        Output.warning("systemAudioUnavailable", "\(error)")
      }
      if useMic { startMicrophone() }
      if tap == nil && (!useMic || MicPermission.status() == "denied" || MicPermission.status() == "restricted") {
        fail("nothingToRecord", "Neither system audio nor the microphone can be recorded")
      }
      Output.emit(["t": "started", "sampleRate": Int(WavWriter.sampleRate)])
      startTimer()
    }
  }

  private func startMicrophone() {
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized:
      launchMicrophone()
    case .notDetermined:
      Output.warning("micPermissionPending", "Waiting for microphone permission; recording system audio meanwhile")
      AVCaptureDevice.requestAccess(for: .audio) { [weak self] granted in
        guard let self else { return }
        self.queue.async {
          guard !self.stopping else { return }
          if granted { self.launchMicrophone() } else { Output.warning("micDenied", "Microphone permission denied; recording system audio only") }
        }
      }
    default:
      Output.warning("micDenied", "Microphone permission denied; recording system audio only")
    }
  }

  private func launchMicrophone() {
    let microphone = Microphone(queue: queue) { [unowned self] in me.append($0, timelineFrame: nowFrame()) }
    do {
      try microphone.start()
      mic = microphone
    } catch let e as CaptureError {
      Output.warning(e.code, e.message)
    } catch {
      Output.warning("micStartFailed", "\(error)")
    }
  }

  private func nowFrame() -> Int {
    Int(Date().timeIntervalSince(startTime) * Double(WavWriter.sampleRate))
  }

  private func startTimer() {
    let t = DispatchSource.makeTimerSource(queue: queue)
    t.schedule(deadline: .now() + .milliseconds(100), repeating: .milliseconds(100))
    t.setEventHandler { [unowned self] in tick() }
    t.resume()
    timer = t
  }

  private func tick() {
    guard !stopping else { return }
    ticks += 1
    let now = nowFrame()
    for track in [me, them] where track.writer.frames < now - Self.starvedFrames {
      track.padTo(now - Self.maxDriftFrames)
    }
    Output.emit(["t": "level", "me": me.takeLevel(), "them": them.takeLevel()])
    if ticks % 10 == 0 {
      me.writer.updateHeader()
      them.writer.updateHeader()
    }
    let elapsed = Double(now) / Double(WavWriter.sampleRate)
    if !silenceChecked, tap != nil, elapsed >= Self.silenceCheckSeconds {
      silenceChecked = true
      if them.peak == 0 {
        Output.warning("systemAudioSilent", "System audio is digital silence: nothing is playing, or the System Audio Recording permission is denied or still pending")
      }
    }
    if let maxSeconds, elapsed >= maxSeconds { stop() }
  }

  func requestStop() {
    queue.async { [weak self] in self?.stop() }
  }

  private func stop() {
    guard !stopping else { return }
    stopping = true
    timer?.cancel()
    tap?.stop()
    mic?.stop()
    let end = max(nowFrame(), me.writer.frames, them.writer.frames)
    Output.log("received frames at 16 kHz: me=\(me.receivedFrames) them=\(them.receivedFrames) peak me=\(me.peak) them=\(them.peak)")
    me.padTo(end)
    them.padTo(end)
    me.writer.close()
    them.writer.close()
    Output.emit(["t": "stopped", "durationMs": end * 1000 / Int(WavWriter.sampleRate)])
    exit(0)
  }

  private func fail(_ code: String, _ message: String) -> Never {
    me.writer.close()
    them.writer.close()
    Output.error(code, message)
    exit(1)
  }
}
