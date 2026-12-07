#!/usr/bin/env bash
# 构建 macOS .app、.dmg 与 .tar.gz。
#
# 用法：
#   bash scripts/package-macos.sh [--version 0.2.0] [--arch x86_64|arm64] [--target <triple>]
#
# 产物：
#   dist/RTodo-<version>-macos-<arch>.dmg
#   dist/RTodo-<version>-macos-<arch>.tar.gz
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION=""
ARCH="$(uname -m)"
TARGET=""
MIN_MACOS="12.0"

usage() {
  sed -n '2,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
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
    --min-macos)
      MIN_MACOS="${2:-}"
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
# CFBundleShortVersionString 只允许数字和点，去掉预发布后缀。
MACOS_VERSION="${VERSION%%-*}"

case "$ARCH" in
  x86_64|amd64)
    ARCH="x86_64"
    DEFAULT_TARGET="x86_64-apple-darwin"
    ;;
  aarch64|arm64)
    ARCH="arm64"
    DEFAULT_TARGET="aarch64-apple-darwin"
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
NAME="RTodo-$VERSION-macos-$ARCH"
STAGE="$DIST/$NAME"
APP="$STAGE/RTodo.app"
DMG="$DIST/$NAME.dmg"
TARBALL="$DIST/$NAME.tar.gz"

echo "构建 RTodo $VERSION ($ARCH / $TARGET)"
cargo build --release --locked -p rtodo-app --target "$TARGET"

BIN="$ROOT/target/$TARGET/release/rtodo"
if [[ ! -x "$BIN" ]]; then
  echo "未找到构建产物：$BIN" >&2
  exit 1
fi

mkdir -p "$DIST"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

install -m 0755 "$BIN" "$APP/Contents/MacOS/rtodo"
install -m 0644 assets/icons/icon.icns "$APP/Contents/Resources/AppIcon.icns"
install -m 0644 README.md "$STAGE/README.md"

sed \
  -e "s/__VERSION__/$MACOS_VERSION/g" \
  -e "s/__BUILD__/$MACOS_VERSION/g" \
  -e "s/__MIN_MACOS__/$MIN_MACOS/g" \
  packaging/macos/Info.plist.in > "$APP/Contents/Info.plist"

# 无开发者证书时使用 ad-hoc 签名，至少保证本机可运行；
# 正式发布建议在 CI 中配置 Apple Developer ID 并做 notarization。
if command -v codesign >/dev/null 2>&1; then
  if codesign --force --deep --sign - "$APP" >/dev/null 2>&1; then
    echo "已使用 ad-hoc 签名：$APP"
  else
    echo "警告：ad-hoc 签名失败，产物仍会生成" >&2
  fi
fi

rm -f "$TARBALL" "$DMG"
tar -czf "$TARBALL" -C "$DIST" "$NAME"
hdiutil create -volname "RTodo $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"

echo ""
echo "产物："
echo "  $DMG"
echo "  $TARBALL"
