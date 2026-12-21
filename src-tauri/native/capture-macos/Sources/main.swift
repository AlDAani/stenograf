import Foundation

setvbuf(stdout, nil, _IOLBF, 0)

func usage() -> Never {
  Output.log("usage: stenograf-capture record --dir DIR [--max-seconds N] [--no-mic] | permissions")
  Output.error("usage", "Invalid arguments")
  exit(1)
}

func runRecord(_ args: [String]) -> Never {
  var dir: String?
  var maxSeconds: Double?
  var useMic = true
  var i = 0
  while i < args.count {
    switch args[i] {
    case "--dir":
      i += 1
      guard i < args.count else { usage() }
      dir = args[i]
    case "--max-seconds":
      i += 1
      guard i < args.count, let n = Double(args[i]), n > 0 else { usage() }
      maxSeconds = n
    case "--no-mic":
      useMic = false
    default:
      usage()
    }
    i += 1
  }
  guard let dir else { usage() }

  let recorder: Recorder
  do {
    recorder = try Recorder(directory: URL(fileURLWithPath: dir), maxSeconds: maxSeconds, useMic: useMic)
  } catch {
    Output.error("outputDir", "Cannot create output files: \(error.localizedDescription)")
    exit(1)
  }

  var signalSources: [DispatchSourceSignal] = []
  for sig in [SIGINT, SIGTERM] {
    signal(sig, SIG_IGN)
    let source = DispatchSource.makeSignalSource(signal: sig, queue: .main)
    source.setEventHandler { recorder.requestStop() }
    source.resume()
    signalSources.append(source)
  }

  Thread.detachNewThread {
    while let line = readLine() {
      if line.trimmingCharacters(in: .whitespaces) == "stop" { break }
    }
    recorder.requestStop()
  }

  recorder.start()
  withExtendedLifetime(signalSources) { dispatchMain() }
}

let arguments = Array(CommandLine.arguments.dropFirst())
switch arguments.first {
case "record":
  runRecord(Array(arguments.dropFirst()))
case "permissions":
  Output.emit(["mic": MicPermission.status(), "systemAudio": "unknown"])
  exit(0)
default:
  usage()
}
