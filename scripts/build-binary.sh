#!/usr/bin/env bash
# Compila Hermes DKN. Si faltan las devel de GTK3/WebKitGTK, prepara un sysroot
# local en .cache/build/sysroot sin tocar el sistema.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
SYS="${SYSROOT:-$ROOT/.cache/build/sysroot}"
PKG_PATH="$SYS/usr/lib64/pkgconfig:$SYS/usr/share/pkgconfig"
export PKG_CONFIG_PATH="$PKG_PATH${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"

if ! pkg-config --exists gtk+-3.0 webkit2gtk-4.1; then
  echo "==> Faltan devel del sistema; preparando sysroot local en $SYS"
  if ! command -v dnf >/dev/null 2>&1; then
    echo "Error: instala gtk3-devel y webkit2gtk4.1-devel (o dnf para el sysroot local)." >&2
    exit 1
  fi
  RPMDIR="$ROOT/.cache/build/rpms"
  mkdir -p "$RPMDIR" "$SYS"
  if ! compgen -G "$RPMDIR/*.rpm" >/dev/null; then
    dnf download --resolve --alldeps --destdir "$RPMDIR" atk-devel gtk3-devel webkit2gtk4.1-devel
  fi
  for rpm in "$RPMDIR"/*.rpm; do
    rpm2cpio "$rpm" | (cd "$SYS" && cpio -idm --quiet 2>/dev/null) || true
  done
  for lib in $(pkg-config --libs gtk+-3.0 webkit2gtk-4.1 2>/dev/null | tr ' ' '\n' | sed -n 's/^-l//p' | sort -u); do
    target="$(ls /usr/lib64/lib${lib}.so.* 2>/dev/null | head -1 || true)"
    if [ -n "$target" ]; then
      ln -sf "$target" "$SYS/usr/lib64/lib${lib}.so"
    fi
  done
fi

export PKG_CONFIG_ALLOW_SYSTEM_CFLAGS=1
export LIBRARY_PATH="$SYS/usr/lib64:${LIBRARY_PATH:-}"
export LD_LIBRARY_PATH="$SYS/usr/lib64:${LD_LIBRARY_PATH:-}"
cargo build --release "$@"
echo "==> Binario: $ROOT/target/release/hermes-dkn"
