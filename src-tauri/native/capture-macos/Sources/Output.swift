import Foundation

enum Output {
  private static let lock = NSLock()

  static func emit(_ object: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]) else { return }
    lock.lock()
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data([0x0A]))
    lock.unlock()
  }

  static func warning(_ code: String, _ message: String) {
    emit(["t": "warning", "code": code, "message": message])
  }

  static func error(_ code: String, _ message: String) {
    emit(["t": "error", "code": code, "message": message])
  }

  static func log(_ message: String) {
    FileHandle.standardError.write(Data("stenograf-capture: \(message)\n".utf8))
  }
}
