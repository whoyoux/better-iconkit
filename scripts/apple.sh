#!/bin/bash
# Exports the examples, compiles them with Xcode and draws them in every theme with Apple's Icon Composer.
# Needs a Mac with Xcode 26 or newer. Usage: scripts/apple.sh <folder>
set -euo pipefail

out=$1
ictool="$(xcode-select -p)/../Applications/Icon Composer.app/Contents/Executables/ictool"
mkdir -p "$out/themes"

compile() { # <icon> <folder> <platform> <device>...
  local icon=$1 to=$2 platform=$3 devices=()
  shift 3
  for device in "$@"; do devices+=(--target-device "$device"); done
  mkdir -p "$to"
  xcrun actool "$icon" --compile "$to" --app-icon AppIcon --include-all-app-icons --enable-on-demand-resources NO \
    --platform "$platform" --minimum-deployment-target 26.0 "${devices[@]}" \
    --output-partial-info-plist "$to/info.plist" --output-format human-readable-text \
    --errors --warnings --notices >"$to/log.txt" 2>&1 || { cat "$to/log.txt"; return 1; }
  xcrun assetutil --info "$to/Assets.car" >"$to/contents.json"
}

one() {
  local svg=$1 name dir icon
  name=$(basename "$svg" .svg)
  dir="$out/$name"
  icon="$dir/apple/AppIcon.icon"
  target/debug/better-iconkit export "$svg" --out "$dir" --for apple,mac
  iconutil -c iconset "$dir/mac/$name.icns" -o "$dir/$name.iconset"
  compile "$icon" "$dir/ios" iphoneos iphone ipad
  compile "$icon" "$dir/macos" macosx mac
  if [ "$name" = stars ]; then
    for part in ios macos; do
      echo "== $part"; ls -la "$dir/$part"; cat "$dir/$part/log.txt" "$dir/$part/info.plist"
      grep -E '"(AssetType|Name|Appearance|RenditionName)"' "$dir/$part/contents.json" | sort | uniq -c
    done
  fi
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
