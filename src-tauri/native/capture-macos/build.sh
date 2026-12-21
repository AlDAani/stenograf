#!/bin/sh
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT_DIR="$HERE/../../binaries"
OUT="$OUT_DIR/stenograf-capture-aarch64-apple-darwin"
mkdir -p "$OUT_DIR"
swiftc -O -swift-version 5 \
  -target arm64-apple-macos14.4 \
  -framework CoreAudio -framework AVFoundation -framework AudioToolbox \
  -Xlinker -sectcreate -Xlinker __TEXT -Xlinker __info_plist -Xlinker "$HERE/Info.plist" \
  -o "$OUT" "$HERE"/Sources/*.swift
codesign --force --sign - --identifier app.stenograf.capture "$OUT"
echo "$OUT"
