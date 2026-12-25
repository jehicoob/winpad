#!/usr/bin/env bash
# Prueba la app real: abre, escribe, sale sin guardar y comprueba qué se recupera.
#
# Usa un paquete aparte con otro identificador, así que no toca tu winpad, sus ajustes ni
# sus notas. Las capturas quedan en target/selftest/. Con un número, mide además un archivo
# de esos MB:  ./scripts/selftest.sh 200
set -euo pipefail

cd "$(dirname "$0")/.."

ID="io.github.jehicoob.winpad.selftest"
APP="target/selftest/winpad.app"
BIN="$APP/Contents/MacOS/winpad"
TMP="$HOME/Library/Containers/$ID/Data/tmp"

cargo build --release --locked -p winpad --features selftest --target-dir target/selftest-build
rm -rf target/selftest
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp -R assets/lproj/ "$APP/Contents/Resources/"
cp assets/Info.plist "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier $ID" "$APP/Contents/Info.plist"
cp target/selftest-build/release/winpad "$BIN"
codesign --force --options runtime --timestamp=none --identifier "$ID" \
  --entitlements assets/winpad.entitlements --sign - "$APP" 2>/dev/null

failed=0
run() { # fase, argumentos…
  local phase="$1"; shift
  echo "── $phase $*"
  local out
  out="$(WINPAD_SELFTEST="$phase" perl -e 'alarm 50; exec @ARGV' "$BIN" "$@" 2>&1)" || true
  grep -vE 'IMKClient|IMKInputSession|TSM ' <<<"$out" || true
  if grep -q '^FALLA' <<<"$out" || ! grep -q '^OK\|MB:' <<<"$out"; then failed=1; fi
}

defaults delete "$ID" >/dev/null 2>&1 || true
run clean -ApplePersistenceIgnoreState YES
run write -AppleLanguages '(es)'
run orphan -ApplePersistenceIgnoreState YES
run restore -AppleLanguages '(en)'
run demo -ApplePersistenceIgnoreState YES -AppleLanguages '(es)'
run demo -ApplePersistenceIgnoreState YES -AppleLanguages '(en)'
if [[ -n "${1:-}" ]]; then WINPAD_SELFTEST_MB="$1" run large -ApplePersistenceIgnoreState YES; fi
cp "$TMP"/*.png target/selftest/ 2>/dev/null || true
exit "$failed"
