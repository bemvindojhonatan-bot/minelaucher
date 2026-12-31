#!/usr/bin/env bash
set -euo pipefail

APP_ID="com.minelaucher.Launcher"
DESKTOP_FILE="$HOME/.local/share/applications/$APP_ID.desktop"
BINARY="$HOME/.local/bin/minelaucher"
ICON="$HOME/.local/share/icons/hicolor/scalable/apps/$APP_ID.svg"

rm -f -- "$DESKTOP_FILE" "$BINARY" "$ICON"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

echo "Atalho, executável e ícone do MineLaucher removidos."
echo "Os dados do usuário em ~/.local/share/minelaucher foram preservados."
