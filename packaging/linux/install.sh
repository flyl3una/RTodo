#!/usr/bin/env bash
# 将 RTodo 安装到当前用户目录（默认 ~/.local）。
#
# 用法：
#   ./install.sh                 # 安装到 ~/.local
#   PREFIX=/usr/local ./install.sh
#   sudo PREFIX=/usr ./install.sh
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
SOURCE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_SRC="$SOURCE_DIR/usr/bin/rtodo"

if [[ ! -x "$BIN_SRC" ]]; then
  echo "未找到 $BIN_SRC，请解压完整的分发包后再运行。" >&2
  exit 1
fi

install -d "$PREFIX/bin"
install -m 0755 "$BIN_SRC" "$PREFIX/bin/rtodo"

install -d "$PREFIX/share/applications" "$PREFIX/share/metainfo"
install -m 0644 "$SOURCE_DIR/usr/share/applications/rtodo.desktop" \
  "$PREFIX/share/applications/rtodo.desktop"
install -m 0644 "$SOURCE_DIR/usr/share/metainfo/com.rtodo.app.metainfo.xml" \
  "$PREFIX/share/metainfo/com.rtodo.app.metainfo.xml"

if [[ -d "$SOURCE_DIR/usr/share/icons" ]]; then
  install -d "$PREFIX/share/icons"
  cp -a "$SOURCE_DIR/usr/share/icons/." "$PREFIX/share/icons/"
fi

if [[ -d "$SOURCE_DIR/usr/share/doc/rtodo" ]]; then
  install -d "$PREFIX/share/doc/rtodo"
  cp -a "$SOURCE_DIR/usr/share/doc/rtodo/." "$PREFIX/share/doc/rtodo/"
fi

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$PREFIX/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "RTodo 已安装到 $PREFIX/bin/rtodo"
if [[ ":$PATH:" != *":$PREFIX/bin:"* ]]; then
  echo "提示：$PREFIX/bin 不在 PATH 中，请将其加入 PATH。"
fi
