#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$ROOT/target/release/minelaucher"
LOCAL_BIN="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
ICON_SOURCE="$ROOT/assets/icons/hicolor/scalable/apps/com.minelaucher.Launcher.svg"
DESKTOP_FILE="$APP_DIR/com.minelaucher.Launcher.desktop"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Erro: Rust/Cargo não encontrado. Instale Rust estável e tente novamente." >&2
  exit 1
fi

echo "Compilando MineLaucher em modo release..."
(cd "$ROOT" && cargo build --release)

if [[ ! -x "$BIN" ]]; then
  echo "Erro: o executável não foi gerado em $BIN" >&2
  exit 1
fi

mkdir -p "$LOCAL_BIN" "$APP_DIR" "$ICON_DIR"
install -m 0755 "$BIN" "$LOCAL_BIN/minelaucher"

if [[ -f "$ICON_SOURCE" ]]; then
  install -m 0644 "$ICON_SOURCE" "$ICON_DIR/com.minelaucher.Launcher.svg"
  ICON_NAME="com.minelaucher.Launcher"
else
  ICON_NAME="applications-games"
fi

# Desktop Entry exige caminho absoluto; escapa caracteres especiais do campo Exec.
EXEC_PATH="$LOCAL_BIN/minelaucher"
EXEC_PATH_ESCAPED="${EXEC_PATH//\\/\\\\}"
EXEC_PATH_ESCAPED="${EXEC_PATH_ESCAPED//\"/\\\"}"

cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=MineLaucher
GenericName=Minecraft Launcher
Comment=Launcher nativo de Minecraft para Linux
Exec="$EXEC_PATH_ESCAPED"
TryExec="$EXEC_PATH_ESCAPED"
Icon=$ICON_NAME
Terminal=false
Categories=Game;
Keywords=Minecraft;Bedrock;Launcher;
StartupNotify=true
StartupWMClass=minelaucher
EOF

chmod 0644 "$DESKTOP_FILE"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi

echo
echo "MineLaucher instalado no menu de aplicativos/jogos."
echo "Atalho: $DESKTOP_FILE"
echo "Executável: $LOCAL_BIN/minelaucher"
echo "Ícone: $ICON_DIR/$ICON_NAME.svg"
echo "Se não aparecer imediatamente, atualize a sessão ou procure por MineLaucher."
