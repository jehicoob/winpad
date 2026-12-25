#!/usr/bin/env bash
# Compila en release y empaqueta target/winpad.app: sandbox de macOS + hardened runtime.
#
# Firma: WINPAD_SIGN_IDENTITY (una identidad de tus llaveros) o, si no, ad-hoc.
# winpad no pide permisos de privacidad (TCC), así que la firma ad-hoc basta para usarlo.
set -euo pipefail

cd "$(dirname "$0")/.."

BUNDLE_ID="io.github.jehicoob.winpad"
APP="target/winpad.app"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)"
ENTITLEMENTS="assets/winpad.entitlements"

if [[ "${WINPAD_UNIVERSAL:-0}" == 1 ]]; then
  # Binario universal (Apple Silicon + Intel), como el de las releases.
  cargo build --release --locked -p winpad --target aarch64-apple-darwin
  cargo build --release --locked -p winpad --target x86_64-apple-darwin
  mkdir -p target/universal
  lipo -create -output target/universal/winpad \
    target/aarch64-apple-darwin/release/winpad \
    target/x86_64-apple-darwin/release/winpad
  BIN="target/universal/winpad"
else
  cargo build --release --locked -p winpad
  BIN="target/release/winpad"
fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp assets/icon/winpad.icns "$APP/Contents/Resources/winpad.icns"
cp -R assets/lproj/ "$APP/Contents/Resources/"
cp assets/Info.plist "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $VERSION" "$APP/Contents/Info.plist"
cp "$BIN" "$APP/Contents/MacOS/winpad"

# Hardened runtime y sandbox (ver assets/winpad.entitlements). Sin sello de tiempo:
# solo lo exige el Developer ID de Apple y evita una llamada de red.
SIGN_FLAGS=(--force --options runtime --timestamp=none --identifier "$BUNDLE_ID"
  --entitlements "$ENTITLEMENTS")
IDENTITY="${WINPAD_SIGN_IDENTITY:--}"
codesign "${SIGN_FLAGS[@]}" --sign "$IDENTITY" "$APP"
codesign --verify --strict "$APP"

SIGNED_WITH="ad-hoc"
[[ "$IDENTITY" != "-" ]] && SIGNED_WITH="$IDENTITY"
echo "Listo: $APP ($VERSION, firma: $SIGNED_WITH, sandbox + hardened runtime)"
