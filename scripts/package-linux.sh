#!/usr/bin/env bash
# 构建 Linux 便携包与 .deb 安装包。
#
# 用法：
#   bash scripts/package-linux.sh [--version 0.2.0] [--arch x86_64|arm64] [--target <triple>]
#
# 产物：
#   dist/RTodo-<version>-linux-<arch>.tar.gz
#   dist/RTodo-<version>-linux-<arch>.deb
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION=""
ARCH="$(uname -m)"
TARGET=""

usage() {
  sed -n '2,12p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      VERSION="${2:-}"
      shift 2
      ;;
    --arch)
      ARCH="${2:-}"
      shift 2
      ;;
    --target)
      TARGET="${2:-}"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "未知参数：$1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

cd "$ROOT"

if [[ -z "$VERSION" ]]; then
  VERSION="$(awk -F'"' '/^version = "/ { print $2; exit }' Cargo.toml)"
fi
VERSION="${VERSION#v}"

case "$ARCH" in
  x86_64|amd64)
    ARCH="x86_64"
    DEB_ARCH="amd64"
    DEFAULT_TARGET="x86_64-unknown-linux-gnu"
    ;;
  aarch64|arm64)
    ARCH="arm64"
    DEB_ARCH="arm64"
    DEFAULT_TARGET="aarch64-unknown-linux-gnu"
    ;;
  *)
    echo "不支持的架构：$ARCH（仅支持 x86_64 / arm64）" >&2
    exit 2
    ;;
esac

if [[ -z "$TARGET" ]]; then
  TARGET="$DEFAULT_TARGET"
fi

DIST="$ROOT/dist"
NAME="RTodo-$VERSION-linux-$ARCH"
STAGE="$DIST/$NAME"
DEB_ROOT="$DIST/.deb-$NAME"

echo "构建 RTodo $VERSION ($ARCH / $TARGET)"
cargo build --release --locked -p rtodo-app --target "$TARGET"

BIN="$ROOT/target/$TARGET/release/rtodo"
if [[ ! -x "$BIN" ]]; then
  echo "未找到构建产物：$BIN" >&2
  exit 1
fi

mkdir -p "$DIST"
rm -rf "$STAGE" "$DEB_ROOT"
mkdir -p \
  "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/metainfo" \
  "$STAGE/usr/share/icons/hicolor/32x32/apps" \
  "$STAGE/usr/share/icons/hicolor/64x64/apps" \
  "$STAGE/usr/share/icons/hicolor/128x128/apps" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps" \
  "$STAGE/usr/share/doc/rtodo"

install -m 0755 "$BIN" "$STAGE/usr/bin/rtodo"
install -m 0644 packaging/linux/rtodo.desktop "$STAGE/usr/share/applications/rtodo.desktop"
install -m 0644 packaging/linux/com.rtodo.app.metainfo.xml "$STAGE/usr/share/metainfo/com.rtodo.app.metainfo.xml"
install -m 0644 assets/icons/32x32.png "$STAGE/usr/share/icons/hicolor/32x32/apps/rtodo.png"
install -m 0644 assets/icons/64x64.png "$STAGE/usr/share/icons/hicolor/64x64/apps/rtodo.png"
install -m 0644 assets/icons/128x128.png "$STAGE/usr/share/icons/hicolor/128x128/apps/rtodo.png"
install -m 0644 "assets/icons/128x128@2x.png" "$STAGE/usr/share/icons/hicolor/256x256/apps/rtodo.png"
install -m 0644 README.md "$STAGE/usr/share/doc/rtodo/README.md"
install -m 0755 packaging/linux/install.sh "$STAGE/install.sh"

# 替换 AppStream 中的版本占位符。
sed -i "s/__VERSION__/$VERSION/g" "$STAGE/usr/share/metainfo/com.rtodo.app.metainfo.xml"

TARBALL="$DIST/$NAME.tar.gz"
rm -f "$TARBALL"
tar -czf "$TARBALL" -C "$DIST" "$NAME"

# .deb 包
mkdir -p "$DEB_ROOT/DEBIAN"
cp -a "$STAGE/usr" "$DEB_ROOT/usr"
cp "$STAGE/install.sh" "$DEB_ROOT/usr/share/doc/rtodo/install.sh" 2>/dev/null || true

cat > "$DEB_ROOT/DEBIAN/control" <<EOF
Package: rtodo
Version: $VERSION
Section: utils
Priority: optional
Architecture: $DEB_ARCH
Maintainer: RTodo Team <rtodo@example.com>
Homepage: https://github.com/rtodo
Depends: libc6, libgcc-s1, libstdc++6, libx11-6, libx11-xcb1, libxcb1, libxcb-render0, libxcb-shape0, libxcb-xfixes0, libxrandr2, libxi6, libxcursor1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1, libfontconfig1, libfreetype6, libegl1, libgl1, libvulkan1
Description: Native cross-platform todo manager
 RTodo is a native desktop todo application built with Rust, GPUI and
 gpui-kit. It supports groups, tags, steps, attachments, statistics and
 multiple themes.
EOF

DEB="$DIST/$NAME.deb"
rm -f "$DEB"
dpkg-deb --build --root-owner-group "$DEB_ROOT" "$DEB" >/dev/null

rm -rf "$STAGE" "$DEB_ROOT"

echo ""
echo "产物："
ls -1 "$DIST" | grep "RTodo-$VERSION-linux-$ARCH" | sed "s#^#  $DIST/#"
