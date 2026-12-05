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
    for ((attempt = 0; attempt < 30; attempt++)); do
      if ! kill -0 "$pid" 2>/dev/null; then break; fi
      sleep 1
    done
    if kill -0 "$pid" 2>/dev/null; then
      echo "The application did not exit after SIGTERM" >&2
      return 1
    fi
    pid=""
  fi
}

cleanup() {
  local status=$?
  if [[ "$status" -ne 0 ]]; then
    if [[ -f "$log" ]]; then cat "$log"; fi
    if [[ -n "$pid" ]] && /usr/bin/sample "$pid" 1 1 -file "$work/launch-sample.txt" >/dev/null 2>&1; then
      head -100 "$work/launch-sample.txt"
    fi
    find "$HOME/Library" -maxdepth 5 \( -name catalogue.sqlite -o -name user-data.sqlite \) -print
  fi
  stop_app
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

installed="$work/Applications/Unlimited Ninja.app"
mkdir "$work/Applications"
ditto "$app" "$installed"

# Query the launched bundle through AppKit so aliases in paths and argv[0] do not affect detection.
cat >"$work/running-app.swift" <<'SWIFT'
import AppKit
import Darwin

let target = URL(fileURLWithPath: CommandLine.arguments[2]).resolvingSymlinksInPath()
let applications = NSRunningApplication.runningApplications(withBundleIdentifier: CommandLine.arguments[1])
guard let app = applications.first(where: { $0.bundleURL?.resolvingSymlinksInPath().path == target.path }),
      app.isFinishedLaunching, app.processIdentifier > 0 else { exit(1) }
#if arch(arm64)
let nativeArchitecture = 0x0100000c // CPU_TYPE_ARM64
#else
let nativeArchitecture = 0x01000007 // CPU_TYPE_X86_64
#endif
guard app.executableArchitecture == nativeArchitecture else { exit(2) }
print(app.processIdentifier)
SWIFT
xcrun swiftc "$work/running-app.swift" -o "$work/running-app"

# A hosted runner has an unused profile. Refuse to reuse a real user's catalogue.
profile="$HOME/Library/Application Support/$bundle_id"
if [[ -e "$profile/catalogue.sqlite" || -e "$profile/user-data.sqlite" ]]; then
  echo "The macOS launch check needs a clean profile: $profile" >&2
  exit 1
fi

start_app() {
  echo "Launching $installed for user $(id -un); expected profile: $profile"
  : >"$log"
  /usr/bin/open -n --stdout "$log" --stderr "$log" "$installed"
  for ((attempt = 0; attempt < 60; attempt++)); do
    pid="$("$work/running-app" "$bundle_id" "$installed" || true)"
    if [[ -n "$pid" ]]; then
      /bin/ps -p "$pid" -o pid=,command=
      return
    fi
    sleep 1
  done
  echo "Launch Services did not finish starting the native app at $installed" >&2
  return 1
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
