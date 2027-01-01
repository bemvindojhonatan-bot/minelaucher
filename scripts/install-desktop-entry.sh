#!/usr/bin/env bash
set -Eeuo pipefail

APP_ID="com.minelaucher.Launcher"
SOURCE_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_FILE="${SOURCE_DIR}/packaging/linux/${APP_ID}.desktop"
TARGET_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
TARGET_FILE="${TARGET_DIR}/${APP_ID}.desktop"

if ! command -v minelaucher >/dev/null 2>&1; then
  printf 'Erro: o executável "minelaucher" não está no PATH.\n' >&2
  printf 'Compile/instale o launcher ou ajuste o PATH antes de registrar o aplicativo.\n' >&2
  exit 1
fi

if [[ ! -f "$SOURCE_FILE" ]]; then
  printf 'Erro: arquivo desktop não encontrado: %s\n' "$SOURCE_FILE" >&2
  exit 1
fi

install -d "$TARGET_DIR"
install -m 0644 "$SOURCE_FILE" "$TARGET_FILE"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$TARGET_DIR" || true
fi

printf 'MineLaucher registrado no menu de aplicativos.\n'
printf 'Arquivo: %s\n' "$TARGET_FILE"
printf 'A associação Abrir com para .mcworld/.mcpack/.mcaddon depende do importador de arquivos, ainda não implementado.\n'
