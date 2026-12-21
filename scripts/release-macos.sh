#!/usr/bin/env bash
# Builds, signs and publishes a macOS release with the updater manifest.
# Usage: scripts/release-macos.sh 0.2.0 "Release notes"
set -euo pipefail

version="${1:?version, e.g. 0.2.0}"
notes="${2:-}"
repo="AlDAani/stenograf"
key="${TAURI_SIGNING_KEY_PATH:-$HOME/.tauri/stenograf.key}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

[[ -z "$(git status --porcelain)" ]] || { echo "working tree is not clean" >&2; exit 1; }
[[ -f "$key" ]] || { echo "signing key not found: $key" >&2; exit 1; }

node scripts/set-version.mjs "$version"
git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json
git diff --cached --quiet || git commit -m "Release $version"

export TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}"
src-tauri/native/capture-macos/build.sh
npx tauri build --bundles app,dmg

bundle="src-tauri/target/release/bundle"
out="$(mktemp -d)"
cp "$bundle/dmg/"*"_${version}_aarch64.dmg" "$out/Stenograf_${version}_macos_arm64.dmg"
cp "$bundle/macos/"*.app.tar.gz "$out/Stenograf_${version}_macos_arm64.app.tar.gz"
cp "$bundle/macos/"*.app.tar.gz.sig "$out/Stenograf_${version}_macos_arm64.app.tar.gz.sig"

node scripts/updater-manifest.mjs \
  --version "$version" \
  --notes "$notes" \
  --platform darwin-aarch64 \
  --url "https://github.com/$repo/releases/download/v$version/Stenograf_${version}_macos_arm64.app.tar.gz" \
  --signature "$out/Stenograf_${version}_macos_arm64.app.tar.gz.sig" \
  --out "$out/latest.json"

git tag "v$version"
git push origin HEAD "v$version"
gh release create "v$version" --repo "$repo" --title "Стенограф $version" --notes "$notes" "$out"/*
echo "published v$version"
