#!/usr/bin/env bash
# Downloads prebuilt macOS libmpv dynamic libraries (media-kit/libmpv-darwin-build)
# for arm64 or amd64 (~10 MB, zero Homebrew dependency), normalizes install names to
# `@rpath/<name>.dylib`, ad-hoc signs them for Apple Silicon, and exports MPV_LIB_DIR.
#
# Usage:
#   setup-macos-mpv.sh <arm64|amd64>
set -euo pipefail

ARCH_INPUT="${1:-arm64}"
case "$ARCH_INPUT" in
  arm64|aarch64) ASSET_ARCH="arm64" ;;
  amd64|x86_64)  ASSET_ARCH="amd64" ;;
  *)
    echo "Unsupported macOS architecture: $ARCH_INPUT (expected arm64 or amd64)" >&2
    exit 1
    ;;
esac

WORK_DIR="${RUNNER_TEMP:-/tmp}/mpv-macos-sdk-${ASSET_ARCH}"
rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR/extracted" "$WORK_DIR/lib"

CURL_HEADERS=(-H "Accept: application/vnd.github+json" -H "User-Agent: cine-nsh-ci")
if [ -n "${GH_TOKEN:-}" ]; then
  CURL_HEADERS+=(-H "Authorization: Bearer ${GH_TOKEN}")
fi

echo "Querying latest media-kit/libmpv-darwin-build release for macOS ${ASSET_ARCH}..."
RELEASE_JSON="$WORK_DIR/release.json"
curl -fsSL "${CURL_HEADERS[@]}" \
  "https://api.github.com/repos/media-kit/libmpv-darwin-build/releases/latest" \
  -o "$RELEASE_JSON"

ASSET_INFO="$(python3 - "$RELEASE_JSON" "$ASSET_ARCH" << 'PY'
import json, re, sys

with open(sys.argv[1], "r", encoding="utf-8") as f:
    data = json.load(f)

arch = sys.argv[2]
patterns = [
    rf"^libmpv-libs_.*_macos-{arch}-video-full\.tar\.gz$",
    rf"^libmpv-libs_.*_macos-{arch}-video-default\.tar\.gz$",
    r"^libmpv-libs_.*_macos-universal-video-full\.tar\.gz$",
    r"^libmpv-libs_.*_macos-universal-video-default\.tar\.gz$",
]
assets = data.get("assets", [])
for pat in patterns:
    for a in assets:
        if re.match(pat, a.get("name", "")):
            print(a["name"])
            print(a["browser_download_url"])
            sys.exit(0)

print("Available macOS assets:", file=sys.stderr)
for a in assets:
    if "macos" in a.get("name", ""):
        print("  " + a["name"], file=sys.stderr)
sys.exit(1)
PY
)"

ASSET_NAME="$(echo "$ASSET_INFO" | sed -n '1p')"
ASSET_URL="$(echo "$ASSET_INFO" | sed -n '2p')"
echo "Downloading ${ASSET_NAME}..."
curl -fsSL "${CURL_HEADERS[@]}" -o "$WORK_DIR/$ASSET_NAME" "$ASSET_URL"

tar -xzf "$WORK_DIR/$ASSET_NAME" -C "$WORK_DIR/extracted"

LIB_DIR="$WORK_DIR/lib"
while IFS= read -r dylib; do
  base="$(basename "$dylib")"
  cp -L "$dylib" "$LIB_DIR/$base"
  chmod 0755 "$LIB_DIR/$base"
done < <(find "$WORK_DIR/extracted" \( -type f -o -type l \) -name '*.dylib')

if [ ! -f "$LIB_DIR/libmpv.dylib" ]; then
  MPV_CANDIDATE="$(find "$LIB_DIR" -maxdepth 1 -name 'libmpv*.dylib' | head -n 1)"
  if [ -z "$MPV_CANDIDATE" ]; then
    echo "ERROR: libmpv*.dylib not found in $ASSET_NAME" >&2
    exit 1
  fi
  ln -sf "$(basename "$MPV_CANDIDATE")" "$LIB_DIR/libmpv.dylib"
fi

# Normalize every bundled dylib's install_name and cross-references to `@rpath/<basename>`
# and thin universal slices if a universal fallback archive was selected.
LIPO_ARCH="$(if [ "$ASSET_ARCH" = "arm64" ]; then echo arm64; else echo x86_64; fi)"
for f in "$LIB_DIR"/*.dylib; do
  [ -L "$f" ] && continue
  if file "$f" | grep -q "universal binary"; then
    lipo "$f" -thin "$LIPO_ARCH" -output "${f}.thin"
    mv "${f}.thin" "$f"
  fi
  base="$(basename "$f")"
  install_name_tool -id "@rpath/${base}" "$f"
  while IFS= read -r dep; do
    [ -z "$dep" ] && continue
    case "$dep" in
      /usr/lib/*|/System/*|@rpath/*|@loader_path/*|@executable_path/*) continue ;;
    esac
    dep_base="$(basename "$dep")"
    if [ -e "$LIB_DIR/$dep_base" ]; then
      install_name_tool -change "$dep" "@rpath/${dep_base}" "$f"
    fi
  done < <(otool -L "$f" | tail -n +2 | awk '{print $1}')
  codesign --force --sign - "$f"
done

if [ -n "${GITHUB_ENV:-}" ]; then
  echo "MPV_LIB_DIR=$LIB_DIR" >> "$GITHUB_ENV"
fi
echo "Configured MPV_LIB_DIR=$LIB_DIR ($(find "$LIB_DIR" -maxdepth 1 -name '*.dylib' | wc -l | tr -d ' ') dylibs)"
ls -lh "$LIB_DIR"
