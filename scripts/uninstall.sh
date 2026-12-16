#!/usr/bin/env bash
# Desinstala winpad: lo cierra, borra /Applications/winpad.app y su contenedor del
# sandbox (preferencias y estado de ventanas). Tus documentos no se tocan.
set -euo pipefail

BUNDLE_ID="io.github.jehicoob.winpad"
DEST="/Applications/winpad.app"
CONTAINER="$HOME/Library/Containers/$BUNDLE_ID"

osascript -e "tell application id \"$BUNDLE_ID\" to quit" >/dev/null 2>&1 || true
sleep 1
if pgrep -x winpad >/dev/null; then
  echo "winpad sigue abierto (¿cambios sin guardar?). Ciérralo y vuelve a ejecutar el script." >&2
  exit 1
fi

if [[ -d "$DEST" ]]; then
  rm -rf "$DEST"
  echo "Eliminado $DEST."
else
  echo "No hay ninguna copia en $DEST."
fi

if [[ -d "$CONTAINER" ]]; then
  rm -rf "$CONTAINER"
  echo "Eliminado el contenedor $CONTAINER."
fi
