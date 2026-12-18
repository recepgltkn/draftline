#!/bin/bash
set -euo pipefail

if [[ $# != 2 ]]; then
    echo "Usage: $0 <ARM64 binary directory> <output directory>" >&2
    exit 2
fi

packaging_dir=$(cd "$(dirname "$0")" && pwd)
binaries=$(cd "$1" && pwd)
mkdir -p "$2"
output=$(cd "$2" && pwd)
if [[ -e "$output/Draftline.app" || -e "$output/Draftline-arm64.dmg" ]]; then
    echo "Output already exists in $output" >&2
    exit 1
fi
scratch=$(mktemp -d "$output/.oxidezap-package.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT

app="$scratch/Draftline.app"
executables="$app/Contents/MacOS"
resources="$app/Contents/Resources"
mkdir -p "$executables" "$resources"
for binary in oxidezap oxidezapd oxidezap-cli draftline-mcp; do
    if [[ $(lipo -archs "$binaries/$binary") != arm64 ]]; then
        echo "Expected a native ARM64 executable: $binary" >&2
        exit 1
    fi
    install -m 755 "$binaries/$binary" "$executables/$binary"
done
install -m 644 "$packaging_dir/Info.plist" "$app/Contents/Info.plist"
install -m 644 "$packaging_dir/../../LICENSE" "$resources/LICENSE"
fonts="$packaging_dir/../../crates/gui/assets/fonts"
install -m 644 "$fonts/noto-color-emoji/NotoColorEmoji-OFL.txt" "$resources/"
install -m 644 "$fonts/noto-sans-arabic/NotoSansArabic-OFL.txt" "$resources/"
install -m 644 "$fonts/lilex/OFL.txt" "$resources/Lilex-OFL.txt"

iconset="$scratch/Draftline.iconset"
mkdir "$iconset"
icon="$packaging_dir/Draftline.png"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$icon" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z "$((size * 2))" "$((size * 2))" "$icon" \
        --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$resources/Draftline.icns"

identity=${OXIDEZAP_SIGN_IDENTITY:--}
signing_options=(--force)
if [[ $identity != - ]]; then
    signing_options=(--force --options runtime --timestamp)
fi
for binary in oxidezapd oxidezap-cli draftline-mcp; do
    if [[ $binary == oxidezapd && $identity != - ]]; then
        codesign --sign "$identity" "${signing_options[@]}" \
            --entitlements "$packaging_dir/Entitlements.plist" "$executables/$binary"
    else
        codesign --sign "$identity" "${signing_options[@]}" "$executables/$binary"
    fi
done
if [[ $identity == - ]]; then
    codesign --sign "$identity" "${signing_options[@]}" "$app"
else
    codesign --sign "$identity" "${signing_options[@]}" \
        --entitlements "$packaging_dir/Entitlements.plist" "$app"
fi
codesign --verify --deep --strict "$app"

ln -s /Applications "$scratch/Applications"
mkdir "$scratch/image"
mv "$app" "$scratch/Applications" "$scratch/image/"
hdiutil create -quiet -volname Draftline -srcfolder "$scratch/image" -format UDZO "$scratch/Draftline-arm64.dmg"

if [[ $identity != - ]]; then
    codesign --sign "$identity" --timestamp "$scratch/Draftline-arm64.dmg"
fi

if [[ -e "$output/Draftline.app" || -e "$output/Draftline-arm64.dmg" ]]; then
    echo "Output already exists in $output" >&2
    exit 1
fi
mv "$scratch/image/Draftline.app" "$scratch/Draftline-arm64.dmg" "$output/"
