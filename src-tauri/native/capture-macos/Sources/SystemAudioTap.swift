import AVFoundation
import CoreAudio

// Tap + private aggregate device layout adapted from Yogurt (github.com/FrigadeHQ/yogurt, MIT License, Copyright (c) 2026 Frigade).
final class SystemAudioTap {
  private var tap = AudioObjectID(kAudioObjectUnknown)
  private var aggregate = AudioObjectID(kAudioObjectUnknown)
  private var procID: AudioDeviceIOProcID?
  private let queue: DispatchQueue
  private let onBuffer: (AVAudioPCMBuffer) -> Void

  init(queue: DispatchQueue, onBuffer: @escaping (AVAudioPCMBuffer) -> Void) {
    self.queue = queue
    self.onBuffer = onBuffer
  }

  func start() throws {
    let excluded = ownProcessObject().map { [$0] } ?? []
    let description = CATapDescription(stereoGlobalTapButExcludeProcesses: excluded)
    description.uuid = UUID()
    description.name = "Stenograf"
    description.isPrivate = true
    description.muteBehavior = .unmuted
    try check(AudioHardwareCreateProcessTap(description, &tap), "AudioHardwareCreateProcessTap")

    var formatAddress = propertyAddress(kAudioTapPropertyFormat)
    var asbd = AudioStreamBasicDescription()
    var size = UInt32(MemoryLayout<AudioStreamBasicDescription>.size)
    try check(AudioObjectGetPropertyData(tap, &formatAddress, 0, nil, &size, &asbd), "kAudioTapPropertyFormat")

    guard let output = defaultOutputDevice(), let outputUID = deviceUID(output) else {
      stop()
      throw CaptureError("noOutputDevice", "No default output device")
    }
    // An aggregate with only the tap never runs; the output device as main sub-device gives it a clock.
    let config: [String: Any] = [
      kAudioAggregateDeviceNameKey: "Stenograf Capture",
      kAudioAggregateDeviceUIDKey: UUID().uuidString,
      kAudioAggregateDeviceMainSubDeviceKey: outputUID,
      kAudioAggregateDeviceSubDeviceListKey: [[kAudioSubDeviceUIDKey: outputUID]],
      kAudioAggregateDeviceIsPrivateKey: true,
      kAudioAggregateDeviceIsStackedKey: false,
      kAudioAggregateDeviceTapAutoStartKey: false,
      kAudioAggregateDeviceTapListKey: [[kAudioSubTapUIDKey: description.uuid.uuidString, kAudioSubTapDriftCompensationKey: true]],
    ]
    try check(AudioHardwareCreateAggregateDevice(config as CFDictionary, &aggregate), "AudioHardwareCreateAggregateDevice")

    // Bluetooth hands-free mode runs the device at 16 kHz while the tap may still report 48 kHz.
    if let rate = nominalSampleRate(aggregate), rate != asbd.mSampleRate { asbd.mSampleRate = rate }
    guard let format = AVAudioFormat(streamDescription: &asbd) else {
      stop()
      throw CaptureError("tapFormat", "Unsupported tap format")
    }
    Output.log("system audio: \(Int(format.sampleRate)) Hz, \(format.channelCount) ch, interleaved=\(format.isInterleaved)")

    let queue = self.queue
    let onBuffer = self.onBuffer
    try check(AudioDeviceCreateIOProcIDWithBlock(&procID, aggregate, nil) { _, inData, _, _, _ in
      let list = UnsafeMutableAudioBufferListPointer(UnsafeMutablePointer(mutating: inData))
      guard let tapBuffer = list.last(where: { $0.mNumberChannels == format.channelCount }) else { return }
      var single = AudioBufferList(mNumberBuffers: 1, mBuffers: tapBuffer)
      guard let view = AVAudioPCMBuffer(pcmFormat: format, bufferListNoCopy: &single, deallocator: nil),
            let mono = monoCopy(view) else { return }
      queue.async { onBuffer(mono) }
    }, "AudioDeviceCreateIOProcIDWithBlock")
    try check(AudioDeviceStart(aggregate, procID), "AudioDeviceStart")
  }

  func stop() {
    if aggregate != kAudioObjectUnknown {
      if let procID {
        AudioDeviceStop(aggregate, procID)
        AudioDeviceDestroyIOProcID(aggregate, procID)
      }
      AudioHardwareDestroyAggregateDevice(aggregate)
    }
    if tap != kAudioObjectUnknown { AudioHardwareDestroyProcessTap(tap) }
    procID = nil
    aggregate = AudioObjectID(kAudioObjectUnknown)
    tap = AudioObjectID(kAudioObjectUnknown)
  }

  private func check(_ status: OSStatus, _ what: String) throws {
    guard status == noErr else {
      stop()
      throw CaptureError("systemAudioUnavailable", "\(what) failed: OSStatus \(status)")
    }
  }
}

struct CaptureError: Error {
  let code: String
  let message: String
  init(_ code: String, _ message: String) {
    self.code = code
    self.message = message
  }
}
