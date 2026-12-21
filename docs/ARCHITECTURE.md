# Architecture

## Layout

```
src-tauri/src/
  core/            Tauri-free core shared by the app and the CLI
    types/         data types, one file per domain, re-exported from mod.rs
    error.rs       AppError: stable code + untranslated detail
    i18n/          strings the core shows itself (exports, CLI, native dialogs)
    audio/ chunking/ engine/ postprocess/ export/ library/ models/ queue/ settings/
    meeting/       two-track meeting transcription: merge, echo filter, speaker tags
    diarize/       Sortformer speaker turns for the call track
  app/             Tauri layer: state, events, commands/, downloads, activity, recording/
  native/capture-macos/  stenograf-capture, the Swift helper that records a call
  cli/             stenograf-cli
src/
  shell/           window frame: sidebar, navigation, drop target, shortcuts
  i18n/            typed UI dictionaries (locales/en, locales/ru), formatting
  lib/             api bridge, types, navigation, browser mock (lib/mock/)
  components/      shared presentational components (menu, toast, overlay)
  features/        cross-screen state and UI: settings, queue, updates, app-info, recording
  screens/<name>/  one folder per screen: Screen.tsx + components/ + hooks/ + utils/
  styles/          design tokens and primitives
```

## Rules

- A module is a folder once it has more than one concern. `mod.rs` holds the public API and re-exports; each concern gets its own file; tests live in `tests.rs` (or `tests/`) next to the code, never in the same file.
- Files stay small: about 300 lines of code, 400 at most. A React component file holds one component.
- Comments only where the code cannot say it: a non-obvious reason, a platform quirk, an invariant, `// SAFETY:`. No comments that restate the code, no section banners, no doc comments on self-explanatory items.
- The core never produces user-facing text in the UI's place. Errors are `ErrorInfo { code, detail }`; the UI translates the code. Text the core must render itself (export headers, CLI, dialogs) comes from `core::i18n::Messages`, one value per locale, so a missing string fails to compile.
- UI text comes only from `useI18n().t`. English (`locales/en/<namespace>.ts`) is the source; Russian is typed as `Widen<typeof en>`, so a missing key fails `tsc`. Numbers, sizes, dates and plurals go through `fmt` and `plural`.
- The UI language setting is `system | ru | en`; `system` follows the OS (`navigator.languages` in the UI, `sys-locale` in the core).

## Meeting recording (prototype, macOS 14.4+)

`stenograf-capture record --dir DIR` writes `me.wav` (microphone) and `them.wav` (everything the Mac plays, through a Core Audio process tap) as 16 kHz mono on one timeline, and reports levels as JSON lines on stdout; a `stop` line on stdin, SIGINT/SIGTERM or a closed stdin ends it. The app spawns it from `app/recording`, so macOS asks for microphone and system-audio access on behalf of Stenograf (`src-tauri/Info.plist`); started from a terminal, the terminal gets asked instead. Nothing joins the call: other participants see no bot and no notice.

After Stop, `core::meeting` transcribes both tracks, drops mic lines that only echo the speakers (text match or a much quieter mic), tags lines `me`/`them`, and, when the Sortformer model is installed, splits `them` into `them:N` with `core::diarize`. The same pipeline runs without the app: `stenograf-cli meeting DIR`.

## Releases and updates

Desktop builds are plain files: there is no server to deploy. `scripts/release-macos.sh <version> "<notes>"` builds and signs the macOS app locally and publishes a GitHub release with the DMG, the updater archive, its signature and `latest.json`. Windows builds need a Windows machine or the `Build` workflow (free on a public repository).


`tauri-plugin-updater` checks `latest.json` on the latest GitHub release, verifies the minisign signature against the public key in `tauri.conf.json`, installs and relaunches via `tauri-plugin-process`. The app checks on launch when `settings.autoUpdate` is on and from Settings on demand. An update found while the queue is working installs once the queue is idle. Release artifacts are signed with the private key in `~/.tauri/stenograf.key` (`TAURI_SIGNING_PRIVATE_KEY`), never committed. The endpoint must be publicly reachable, so releases have to be public.
