#!/usr/bin/env bash
# Builds a self-contained AppImage for Cine NSH on x86_64 or aarch64.
#
# Usage:
#   build-appimage.sh <binary> <arch: amd64|arm64> <output_appimage>
set -euo pipefail

BIN="${1:?binary path required}"
ARCH_LABEL="${2:?arch label (amd64|arm64) required}"
OUT_APPIMAGE="${3:?output AppImage path required}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

case "$ARCH_LABEL" in
  amd64|x86_64) APPIMAGE_ARCH="x86_64" ;;
  arm64|aarch64) APPIMAGE_ARCH="aarch64" ;;
  *)
    echo "Unsupported architecture: $ARCH_LABEL" >&2
    exit 1
    ;;
esac

WORK_DIR="$(mktemp -d "${RUNNER_TEMP:-/tmp}/cine-nsh-appimage.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

APPDIR="$WORK_DIR/CineNSH.AppDir"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/lib" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
  "$APPDIR/usr/share/metainfo"

cp "$BIN" "$APPDIR/usr/bin/cine-nsh"
strip "$APPDIR/usr/bin/cine-nsh" || true
chmod 0755 "$APPDIR/usr/bin/cine-nsh"

# Bundle libmpv and its non-system codec/render shared libraries.
bash "$SCRIPT_DIR/bundle-libs.sh" "$APPDIR/usr/bin/cine-nsh" "$APPDIR/usr/lib"

# Patch DT_RUNPATH so cine-nsh and bundled libraries resolve each other via $ORIGIN without
# setting global LD_LIBRARY_PATH (which would leak into child processes such as xdg-open/yt-dlp
# or shadow host GTK4 transitive dependencies).
if ! command -v patchelf >/dev/null 2>&1; then
  echo "ERROR: patchelf is required to configure isolated DT_RUNPATH for AppImage" >&2
  exit 1
fi

patchelf --set-rpath '$ORIGIN/../lib' "$APPDIR/usr/bin/cine-nsh"
while IFS= read -r so_file; do
  # Normalize any bundled absolute DT_NEEDED paths (e.g. /usr/lib/libmujs.so) to plain SONAMEs.
  while IFS= read -r needed; do
    case "$needed" in
      /*)
        base="$(basename "$needed")"
        if [ -f "$APPDIR/usr/lib/$base" ]; then
          patchelf --replace-needed "$needed" "$base" "$so_file"
        fi
        ;;
    esac
  done < <(LC_ALL=C readelf -d "$so_file" 2>/dev/null | sed -n 's/.*(NEEDED).*Shared library: \[\([^]]*\)\].*/\1/p')
  patchelf --set-rpath '$ORIGIN' "$so_file"
done < <(find "$APPDIR/usr/lib" -maxdepth 1 -type f)

# Verify zero unresolved shared libraries for cine-nsh and all bundled libraries via DT_RUNPATH.
MISSING="$(
  {
    LC_ALL=C ldd "$APPDIR/usr/bin/cine-nsh"
    while IFS= read -r so_file; do
      LC_ALL=C ldd "$so_file"
    done < <(find "$APPDIR/usr/lib" -maxdepth 1 -type f)
  } | grep 'not found' || true
)"
if [ -n "$MISSING" ]; then
  echo "ERROR: Unresolved shared libraries in AppDir:" >&2
  echo "$MISSING" >&2
  exit 1
fi

# Desktop entry, icon, and AppStream metadata.
DESKTOP_SRC="$SCRIPT_DIR/io.github.dongfengweixiao.cine_nsh.desktop"
METAINFO_SRC="$SCRIPT_DIR/io.github.dongfengweixiao.cine_nsh.metainfo.xml"
ICON_SRC="$REPO_ROOT/assets/icons/apps/io.github.dongfengweixiao.cine_nsh.svg"

cp "$DESKTOP_SRC" "$APPDIR/usr/share/applications/io.github.dongfengweixiao.cine_nsh.desktop"
cp "$DESKTOP_SRC" "$APPDIR/io.github.dongfengweixiao.cine_nsh.desktop"
cp "$METAINFO_SRC" "$APPDIR/usr/share/metainfo/io.github.dongfengweixiao.cine_nsh.metainfo.xml"
cp "$ICON_SRC" "$APPDIR/usr/share/icons/hicolor/scalable/apps/io.github.dongfengweixiao.cine_nsh.svg"
cp "$ICON_SRC" "$APPDIR/io.github.dongfengweixiao.cine_nsh.svg"
ln -sf io.github.dongfengweixiao.cine_nsh.svg "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail
HERE="$(dirname "$(readlink -f "$0")")"
export XDG_DATA_DIRS="$HERE/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export GSK_RENDERER="${GSK_RENDERER:-gl}"
exec "$HERE/usr/bin/cine-nsh" "$@"
EOF
chmod 0755 "$APPDIR/AppRun"

APPIMAGETOOL="$WORK_DIR/appimagetool-${APPIMAGE_ARCH}.AppImage"
if command -v appimagetool >/dev/null 2>&1; then
  APPIMAGETOOL="$(command -v appimagetool)"
else
  URL="https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${APPIMAGE_ARCH}.AppImage"
  echo "Downloading appimagetool from $URL ..."
  curl -fsSL -o "$APPIMAGETOOL" "$URL"
  chmod +x "$APPIMAGETOOL"
fi

mkdir -p "$(dirname "$OUT_APPIMAGE")"
ARCH="$APPIMAGE_ARCH" APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"
ls -lh "$OUT_APPIMAGE"
