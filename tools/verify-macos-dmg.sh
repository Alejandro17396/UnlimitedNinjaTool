#!/usr/bin/env bash
set -euo pipefail

dmg="$(cd "$(dirname "${1:?Pass the DMG path}")" && pwd)/$(basename "$1")"
work="$(mktemp -d)"
mount="$work/mount"
log="$work/launch.log"
pid=""
mounted=false

stop_app() {
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    pid=""
  fi
}

cleanup() {
  local status=$?
  stop_app
  if [[ "$status" -ne 0 && -f "$log" ]]; then cat "$log"; fi
  if [[ "$mounted" == true ]]; then hdiutil detach "$mount" -quiet; fi
}
trap cleanup EXIT

mkdir "$mount"
hdiutil verify "$dmg"
hdiutil attach "$dmg" -readonly -nobrowse -mountpoint "$mount" -quiet
mounted=true

app="$mount/Unlimited Ninja.app"
plist="$app/Contents/Info.plist"
executable="$app/Contents/MacOS/$(/usr/libexec/PlistBuddy -c 'Print CFBundleExecutable' "$plist")"
bundle_id="$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$plist")"
lipo -info "$executable"
lipo "$executable" -verify_arch x86_64 arm64
codesign --verify --deep --strict --verbose=2 "$app"
codesign -dv --verbose=4 "$app" 2>&1 | grep '^Signature=adhoc$'
node tools/verify-desktop-distribution.mjs resources "$app/Contents/Resources"

# A hosted runner has an unused profile. Refuse to reuse a real user's catalogue.
profile="$HOME/Library/Application Support/$bundle_id"
if [[ -e "$profile/catalogue.sqlite" || -e "$profile/user-data.sqlite" ]]; then
  echo "The macOS launch check needs a clean profile: $profile" >&2
  exit 1
fi

start_app() {
  (cd "$work" && exec /usr/bin/arch "-$(uname -m)" "$executable") >"$log" 2>&1 &
  pid=$!
}

verify_launch() {
  for ((attempt = 0; attempt < 120; attempt++)); do
    kill -0 "$pid"
    if [[ -f "$profile/catalogue.sqlite" && -f "$profile/user-data.sqlite" ]]; then
      node tools/verify-desktop-distribution.mjs profile "$profile/catalogue.sqlite"
      kill -0 "$pid"
      return
    fi
    sleep 1
  done
  echo "Timed out waiting for the packaged app to initialize its profile" >&2
  return 1
}

start_app
verify_launch
stop_app
start_app
sleep 3
verify_launch
echo "Verified native launch and reopen on $(uname -m)"
