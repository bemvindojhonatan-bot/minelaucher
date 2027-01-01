#!/usr/bin/env bash
# Read-only snapshot for MineLaucher/Minecraft stress tests.
# Does not install packages, change settings, or stop/start processes.
set -u

OUT="${TMPDIR:-/tmp}/minelaucher-stress-$(date +%Y%m%d-%H%M%S).txt"
exec > >(tee "$OUT") 2>&1

section() { printf '\n========== %s ==========\n' "$1"; }
have() { command -v "$1" >/dev/null 2>&1; }

section "CAPTURE"
printf 'Data: %s\n' "$(date --iso-8601=seconds 2>/dev/null || date)"
printf 'Relatório: %s\n' "$OUT"
printf 'Sessão: %s / DISPLAY=%s / WAYLAND_DISPLAY=%s\n' "${XDG_SESSION_TYPE:-desconhecida}" "${DISPLAY:-ausente}" "${WAYLAND_DISPLAY:-ausente}"

section "JANELAS ABERTAS"
if have wmctrl; then
  wmctrl -lpG 2>&1 || echo "wmctrl não conseguiu consultar o display atual."
elif have xwininfo; then
  xwininfo -root -tree 2>&1 || echo "xwininfo não conseguiu consultar o display atual."
else
  echo "wmctrl/xwininfo não encontrados; lista de janelas indisponível."
fi

section "PROCESSOS COM MAIOR USO DE CPU"
ps -eo pid,ppid,comm,%cpu,%mem,rss,etime --sort=-%cpu | head -n 21

section "PROCESSOS RELACIONADOS AO MINECRAFT"
ps -eo pid,ppid,comm,%cpu,%mem,rss,etime | awk '
  NR == 1 || tolower($3) ~ /(minecraft|mcpelauncher|bedrock|java|waydroid|emulator|flatpak)/ {
    print
  }'

section "MEMÓRIA E CARGA"
free -h
uptime

section "CPU"
if have lscpu; then
  lscpu | grep -E 'Architecture:|CPU\(s\):|Model name:|Thread\(s\) per core:|Core\(s\) per socket:'
else
  grep -m1 'model name' /proc/cpuinfo 2>/dev/null || true
fi

section "GPU E DRIVER PCI"
if have lspci; then
  lspci -nnk | grep -A3 -Ei 'VGA compatible controller|3D controller|Display controller' || true
else
  echo "lspci não encontrado."
fi

section "OPENGL"
if have glxinfo; then
  glxinfo -B 2>&1
else
  echo "glxinfo não encontrado (opcional: mesa-utils)."
fi

section "VULKAN"
if have vulkaninfo; then
  vulkaninfo --summary 2>&1
else
  echo "vulkaninfo não encontrado (opcional: vulkan-tools)."
fi

section "FIM"
echo "Diagnóstico somente leitura concluído."
echo "FPS e frame time precisam ser anotados separadamente dentro do Minecraft."
