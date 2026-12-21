import Foundation

final class WavWriter {
  static let sampleRate: UInt32 = 16_000
  private let handle: FileHandle
  private(set) var frames: Int = 0
  private var headerFrames: Int = -1

  init(url: URL) throws {
    FileManager.default.createFile(atPath: url.path, contents: nil)
    handle = try FileHandle(forWritingTo: url)
    handle.write(Self.header(dataBytes: 0))
  }

  func append(_ samples: [Int16]) {
    guard !samples.isEmpty else { return }
    samples.withUnsafeBufferPointer { handle.write(Data(buffer: $0)) }
    frames += samples.count
  }

  func appendSilence(_ count: Int) {
    guard count > 0 else { return }
    append([Int16](repeating: 0, count: count))
  }

  func updateHeader() {
    guard headerFrames != frames else { return }
    let end = handle.offsetInFile
    handle.seek(toFileOffset: 0)
    handle.write(Self.header(dataBytes: UInt32(frames * 2)))
    handle.seek(toFileOffset: end)
    headerFrames = frames
  }

  func close() {
    updateHeader()
    try? handle.synchronize()
    try? handle.close()
  }

  private static func header(dataBytes: UInt32) -> Data {
    var d = Data()
    func u32(_ v: UInt32) { withUnsafeBytes(of: v.littleEndian) { d.append(contentsOf: $0) } }
    func u16(_ v: UInt16) { withUnsafeBytes(of: v.littleEndian) { d.append(contentsOf: $0) } }
    d.append(contentsOf: Array("RIFF".utf8)); u32(36 + dataBytes)
    d.append(contentsOf: Array("WAVE".utf8))
    d.append(contentsOf: Array("fmt ".utf8)); u32(16); u16(1); u16(1)
    u32(sampleRate); u32(sampleRate * 2); u16(2); u16(16)
    d.append(contentsOf: Array("data".utf8)); u32(dataBytes)
    return d
  }
}
