#!/usr/bin/env bash
# Builds a self-contained single-file `.flatpak` bundle for Cine NSH on x86_64 or aarch64
# against `org.gnome.Platform//48`, and verifies zero missing shared libraries inside the runtime.
#
# Usage:
#   build-flatpak.sh <binary> <arch: amd64|arm64> <output_flatpak>
set -euo pipefail

BIN="${1:?binary path required}"
ARCH_LABEL="${2:?arch label (amd64|arm64) required}"
OUT_FLATPAK="${3:?output .flatpak path required}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

case "$ARCH_LABEL" in
  amd64|x86_64) FLATPAK_ARCH="x86_64" ;;
  arm64|aarch64) FLATPAK_ARCH="aarch64" ;;
  *)
    echo "Unsupported architecture: $ARCH_LABEL" >&2
    exit 1
    ;;
esac

WORK_DIR="$(mktemp -d "${RUNNER_TEMP:-/tmp}/cine-nsh-flatpak.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

mkdir -p "$WORK_DIR/stage/libs" "$WORK_DIR/repo"
cp "$BIN" "$WORK_DIR/stage/cine-nsh"
strip "$WORK_DIR/stage/cine-nsh" || true
chmod 0755 "$WORK_DIR/stage/cine-nsh"

cp "$SCRIPT_DIR/io.github.dongfengweixiao.cine_nsh.yml" "$WORK_DIR/"
cp "$SCRIPT_DIR/io.github.dongfengweixiao.cine_nsh.desktop" "$WORK_DIR/"
cp "$SCRIPT_DIR/io.github.dongfengweixiao.cine_nsh.metainfo.xml" "$WORK_DIR/"
cp "$REPO_ROOT/assets/icons/apps/io.github.dongfengweixiao.cine_nsh.svg" "$WORK_DIR/"

RUNTIME_LOC="$(flatpak info --user --show-location "org.gnome.Platform/${FLATPAK_ARCH}/48")"
RUNTIME_LIB_DIR="${RUNTIME_LOC}/files/lib"
echo "Inspecting Flatpak runtime libs in: $RUNTIME_LIB_DIR"

bash "$SCRIPT_DIR/bundle-libs.sh" "$WORK_DIR/stage/cine-nsh" "$WORK_DIR/stage/libs" "$RUNTIME_LIB_DIR"

flatpak-builder \
  --user \
  --arch="$FLATPAK_ARCH" \
  --force-clean \
  --disable-rofiles-fuse \
  --repo="$WORK_DIR/repo" \
  "$WORK_DIR/build" \
  "$WORK_DIR/io.github.dongfengweixiao.cine_nsh.yml"

echo "Verifying shared library resolution inside org.gnome.Platform//48..."
MISSING="$(
  {
    flatpak build "$WORK_DIR/build" ldd /app/bin/cine-nsh
    if [ -f "$WORK_DIR/build/files/lib/libmpv.so.2" ]; then
      flatpak build "$WORK_DIR/build" ldd /app/lib/libmpv.so.2
    fi
  } | grep 'not found' || true
)"
if [ -n "$MISSING" ]; then
  echo "ERROR: Unresolved shared libraries inside Flatpak sandbox:" >&2
  echo "$MISSING" >&2
  exit 1
fi

mkdir -p "$(dirname "$OUT_FLATPAK")"
flatpak build-bundle \
  --arch="$FLATPAK_ARCH" \
  --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
  "$WORK_DIR/repo" \
  "$OUT_FLATPAK" \
  io.github.dongfengweixiao.cine_nsh

ls -lh "$OUT_FLATPAK"
