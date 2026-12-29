#!/bin/bash
# Exports the examples, compiles them with Xcode and draws them in every theme with Apple's Icon Composer.
# Needs a Mac with Xcode 26 or newer. Usage: scripts/apple.sh <folder>
set -euo pipefail

out=$1
ictool="$(xcode-select -p)/../Applications/Icon Composer.app/Contents/Executables/ictool"
mkdir -p "$out/themes"

compile() { # <icon> <folder> <platform> <version>
  mkdir -p "$2"
  xcrun actool "$1" --compile "$2" --app-icon AppIcon --include-all-app-icons \
    --platform "$3" --minimum-deployment-target "$4" --target-device iphone --target-device ipad --target-device mac \
    --output-partial-info-plist "$2/info.plist" --output-format human-readable-text \
    --errors --warnings --notices >"$2/log.txt" 2>&1 || { cat "$2/log.txt"; return 1; }
  if grep -E 'error:|warning:' "$2/log.txt"; then return 1; fi
  test -s "$2/Assets.car" || { cat "$2/log.txt"; echo "$1: nothing was compiled for $3"; return 1; }
}

one() {
  local svg=$1 name dir icon
  name=$(basename "$svg" .svg)
  dir="$out/$name"
  icon="$dir/apple/AppIcon.icon"
  target/debug/better-iconkit export "$svg" --out "$dir" --for apple,mac
  iconutil -c iconset "$dir/mac/$name.icns" -o "$dir/$name.iconset"
  compile "$icon" "$dir/ios" iphoneos 26.0
  compile "$icon" "$dir/macos" macosx 26.0
  for theme in Default Dark ClearLight ClearDark TintedLight TintedDark; do
    "$ictool" "$icon" --export-image --output-file "$out/themes/$name-ios-$theme.png" \
      --platform iOS --rendition "$theme" --width 256 --height 256 --scale 1
  done
  "$ictool" "$icon" --export-image --output-file "$out/themes/$name-macos-Default.png" \
    --platform macOS --rendition Default --width 256 --height 256 --scale 1
  echo "$name: fine"
}

pids=()
for svg in examples/*/icons/*.svg; do
  one "$svg" &
  pids+=($!)
done
for pid in "${pids[@]}"; do wait "$pid"; done
