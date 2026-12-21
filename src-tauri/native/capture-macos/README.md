# stenograf-capture (macOS)

Records a call as two 16 kHz mono WAV tracks on one timeline: `me.wav` (microphone) and `them.wav` (everything the Mac plays, via a Core Audio process tap). No bot joins the call.

Build: `./build.sh` → `src-tauri/binaries/stenograf-capture-aarch64-apple-darwin` (swiftc from the Command Line Tools, ad-hoc signed, Info.plist embedded).

```
stenograf-capture record --dir DIR [--max-seconds N] [--no-mic]
stenograf-capture permissions
```

Permissions are attributed by macOS to the responsible process, i.e. the app that launched the helper (the Stenograf app, or the terminal in development). That app's own Info.plist needs `NSMicrophoneUsageDescription` and `NSAudioCaptureUsageDescription`. Without System Audio Recording permission the tap delivers digital silence and the helper emits a `systemAudioSilent` warning.
