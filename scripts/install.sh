#!/usr/bin/env bash
# Compila, empaqueta e instala winpad en /Applications, y lo abre.
set -euo pipefail

cd "$(dirname "$0")/.."
./scripts/bundle.sh

DEST="/Applications/winpad.app"
# Cierre ordenado: si hay cambios sin guardar, winpad pregunta antes de salir.
osascript -e 'tell application id "io.github.jehicoob.winpad" to quit' >/dev/null 2>&1 || true
for _ in 1 2 3 4 5 6 7 8 9 10; do
  pgrep -x winpad >/dev/null || break
  sleep 0.5
done
if pgrep -x winpad >/dev/null; then
  echo "winpad sigue abierto (¿cambios sin guardar?). Ciérralo y vuelve a ejecutar el script." >&2
  exit 1
fi

rm -rf "$DEST"
ditto target/winpad.app "$DEST"
echo "Instalado en $DEST."
open "$DEST"
