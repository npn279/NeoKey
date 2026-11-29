#!/bin/sh
# Builds target/NeoKey.app with bundle.sh, then packs it into
# target/NeoKey-<version>.dmg with an Applications shortcut for drag-and-drop install.
set -eu

workspace=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
target="$workspace/target"

bundle=$("$workspace/neokey-mac/bundle.sh" | tail -n 1)
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")
dmg="$target/NeoKey-$version.dmg"

staging=$(mktemp -d "$target/dmg-staging.XXXXXX")
trap 'rm -rf "$staging"' EXIT
ditto "$bundle" "$staging/NeoKey.app"
ln -s /Applications "$staging/Applications"

rm -f "$dmg"
hdiutil create -quiet -volname "NeoKey $version" -srcfolder "$staging" \
    -fs HFS+ -format UDZO -imagekey zlib-level=9 "$dmg"
hdiutil verify -quiet "$dmg"
printf '%s\n' "$dmg"
