#!/usr/bin/env bash
# Genera target/winpad-<versión>.dmg (+ .sha256) con la app y un acceso a Aplicaciones.
set -euo pipefail

cd "$(dirname "$0")/.."
./scripts/bundle.sh

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
DMG="target/winpad-$VERSION.dmg"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

ditto target/winpad.app "$STAGE/winpad.app"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -quiet -volname "winpad $VERSION" -srcfolder "$STAGE" -format UDZO "$DMG"
(cd target && shasum -a 256 "winpad-$VERSION.dmg" > "winpad-$VERSION.dmg.sha256")
echo "Listo: $DMG"
