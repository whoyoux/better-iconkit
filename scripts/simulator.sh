#!/bin/bash
# Builds a tiny app with each example icon, puts the apps on the home screen of an iPhone simulator
# and takes a picture of it in light and dark. Needs a Mac with Xcode 26 or newer.
# Usage: scripts/simulator.sh <folder>
set -euo pipefail

out=$1
mkdir -p "$out"
phone=$(xcrun simctl list devices available -j | python3 -c '
import json, sys
phones = [d["udid"] for r, ds in json.load(sys.stdin)["devices"].items() if "iOS-26" in r for d in ds if "iPhone" in d["name"]]
print(phones[0])')
xcrun simctl boot "$phone"

cat >"$out/main.swift" <<'SWIFT'
import SwiftUI

struct Sample: App {
    var body: some Scene { WindowGroup { Text("Better IconKit") } }
}
Sample.main()
SWIFT
xcrun -sdk iphonesimulator swiftc -target "$(uname -m)-apple-ios26.0-simulator" "$out/main.swift" -o "$out/Sample"

for svg in examples/*/icons/*.svg; do
  name=$(basename "$svg" .svg)
  app="$out/$name.app"
  mkdir -p "$app"
  target/debug/better-iconkit export "$svg" --out "$out/$name" --for apple
  xcrun actool "$out/$name/apple/AppIcon.icon" --compile "$app" --app-icon AppIcon --platform iphonesimulator \
    --minimum-deployment-target 26.0 --target-device iphone --output-partial-info-plist "$out/$name/icon.plist" >/dev/null
  cp "$out/Sample" "$app/Sample"
  cat >"$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.better-iconkit.$name</string>
<key>CFBundleExecutable</key><string>Sample</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>MinimumOSVersion</key><string>26.0</string>
<key>UILaunchScreen</key><dict/>
</dict></plist>
PLIST
  /usr/libexec/PlistBuddy -c "Merge $out/$name/icon.plist" "$app/Info.plist"
  codesign --force --sign - "$app"
done

xcrun simctl bootstatus "$phone"
for app in "$out"/*.app; do xcrun simctl install "$phone" "$app"; done
# Opening an app and closing it again brings the home screen page with the newest apps forward.
xcrun simctl launch "$phone" dev.better-iconkit.stars
sleep 3
xcrun simctl terminate "$phone" dev.better-iconkit.stars
for look in light dark; do
  xcrun simctl ui "$phone" appearance "$look"
  sleep 4
  xcrun simctl io "$phone" screenshot "$out/home-$look.png"
done
