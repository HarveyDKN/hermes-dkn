#!/usr/bin/env bash
# Construye Hermes DKN y su AppImage. Requiere las devel de GTK3/WebKitGTK 4.1.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
APP="Hermes-DKN"
APPDIR="$ROOT/.cache/appimage/${APP}.AppDir"
TOOL="${APPIMAGETOOL:-$ROOT/.cache/tools/appimagetool-x86_64.AppImage}"

echo "==> Compilando binario release"
SYSROOT="${SYSROOT:-}" "$ROOT/scripts/build-binary.sh"

mkdir -p "$ROOT/.cache/tools" "$ROOT/dist"
if [ ! -x "$TOOL" ]; then
  echo "==> Descargando appimagetool oficial"
  curl -fsSL -o "$TOOL" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
  chmod +x "$TOOL"
fi

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
  "$APPDIR/usr/share/metainfo"
cp "$ROOT/target/release/hermes-dkn" "$APPDIR/usr/bin/hermes-dkn"
cp "$ROOT/packaging/AppRun" "$APPDIR/AppRun"
cp "$ROOT/packaging/hermes-dkn.desktop" "$APPDIR/hermes-dkn.desktop"
cp "$ROOT/assets/hermes-dkn.svg" "$APPDIR/hermes-dkn.svg"
cp "$ROOT/packaging/hermes-dkn.desktop" "$APPDIR/usr/share/applications/hermes-dkn.desktop"
cp "$ROOT/assets/hermes-dkn.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/hermes-dkn.svg"
cp "$ROOT/packaging/hermes-dkn.metainfo.xml" "$APPDIR/usr/share/metainfo/hermes-dkn.metainfo.xml"
chmod +x "$APPDIR/AppRun" "$APPDIR/usr/bin/hermes-dkn"

OUT="$ROOT/dist/${APP}-${VERSION}-${ARCH}.AppImage"
echo "==> Generando $OUT"
if [[ "$TOOL" == *.AppImage ]]; then
  ARCH="$ARCH" "$TOOL" --appimage-extract-and-run --no-appstream "$APPDIR" "$OUT"
else
  ARCH="$ARCH" "$TOOL" --no-appstream "$APPDIR" "$OUT"
fi
chmod +x "$OUT"
(cd "$ROOT/dist" && sha256sum "$(basename "$OUT")" > SHA256SUMS)
echo "==> Listo: $OUT"
