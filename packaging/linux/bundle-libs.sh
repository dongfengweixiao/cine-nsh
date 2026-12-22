#!/usr/bin/env bash
# Collects non-base runtime shared libraries (libmpv and its codec/render dependencies)
# required by the compiled `cine-nsh` binary into a target directory.
#
# Traces direct DT_NEEDED edges (via `readelf -d`) rather than flat `ldd` output so
# transitive dependencies of excluded host libraries (such as GTK4's libcups/libcolord)
# are never pulled into the bundle.
#
# Usage:
#   bundle-libs.sh <binary> <dest_lib_dir> [flatpak_runtime_lib_dir]
set -euo pipefail

BIN="${1:?binary path required}"
DEST="${2:?destination lib dir required}"
RUNTIME_LIB_DIR="${3:-}"

mkdir -p "$DEST"

declare -A RUNTIME_SONAMES=()
if [ -n "$RUNTIME_LIB_DIR" ] && [ -d "$RUNTIME_LIB_DIR" ]; then
  while IFS= read -r so_name; do
    RUNTIME_SONAMES["$so_name"]=1
  done < <(find "$RUNTIME_LIB_DIR" \( -type f -o -type l \) -name '*.so*' -printf '%f\n')
fi

is_excluded() {
  local name="$1"

  # Core loader / C / C++ / GPU driver libraries must always come from the host/runtime.
  case "$name" in
    linux-vdso.so*|ld-linux*.so*|libc.so*|libm.so*|libdl.so*|librt.so*|libpthread.so*|\
    libresolv.so*|libutil.so*|libanl.so*|libnsl.so*|libnss_*.so*|libgcc_s.so*|libstdc++.so*|\
    libmvec.so*|libGL.so*|libGLX.so*|libEGL.so*|libGLdispatch.so*|libOpenGL.so*|libGLESv2.so*|\
    libvulkan.so*|libdrm.so*|libdrm_*.so*|libgbm.so*)
      return 0
      ;;
  esac

  # Flatpak mode: exclude every SONAME already shipped by `org.gnome.Platform`, and bundle
  # everything else required by `cine-nsh` / `libmpv` so `ldd` inside the runtime has zero gaps.
  if [ -n "$RUNTIME_LIB_DIR" ]; then
    [ -n "${RUNTIME_SONAMES[$name]+x}" ] && return 0
    return 1
  fi

  # AppImage mode: exclude ONLY ABI-stable host OS base, display, hardware video, audio daemon,
  # and host GTK4/GLib/Cairo/Pango stack libraries.
  #
  # Intentionally NOT excluded (bundled into AppDir/usr/lib with isolated DT_RUNPATH) because
  # their SONAMEs or availability vary across Linux distributions:
  #   - libxml2.so*    (libxml2.so.2 on Ubuntu 24.04 vs libxml2.so.16 on Arch / Fedora 43+)
  #   - libjpeg.so*    (libjpeg.so.8 on Ubuntu vs libjpeg.so.62 on Fedora / RHEL / openSUSE)
  #   - libbz2.so*     (libbz2.so.1.0 on Ubuntu vs libbz2.so.1 on Fedora / RHEL)
  #   - libtiff.so*    (libtiff.so.6 vs libtiff.so.5 across distros)
  #   - libcrypt.so*   (libcrypt.so.1 on Ubuntu vs libcrypt.so.2 on Fedora / RHEL 9+)
  #   - libselinux.so* (absent on Arch Linux and other non-SELinux distros)
  #   - libbrotli*.so*, liblz4.so*, libthai.so*, libdatrie.so*, libgraphite2.so*
  case "$name" in
    libz.so*|libsystemd.so*|libcap.so*|libmount.so*|\
    libblkid.so*|libuuid.so*|libffi.so*|libpcre2-*.so*|libexpat.so*|libdbus-1.so*|\
    libgpg-error.so*|libgcrypt.so*|liblzma.so*|libzstd.so*|\
    libepoxy.so*|libwayland-*.so*|libX11*.so*|libXext.so*|libXrender.so*|libXrandr.so*|\
    libXi.so*|libXfixes.so*|libXcursor.so*|libXdamage.so*|libXcomposite.so*|libXinerama.so*|\
    libxcb*.so*|libxkbcommon*.so*|libXau.so*|libXdmcp.so*|libva.so*|libva-*.so*|libvdpau.so*|\
    libasound.so*|libpulse*.so*|libpipewire-*.so*|libspa-*.so*|\
    libgtk-4.so*|libgdk_pixbuf-2.0.so*|libgio-2.0.so*|libglib-2.0.so*|libgobject-2.0.so*|\
    libgmodule-2.0.so*|libgthread-2.0.so*|libcairo*.so*|libpango*.so*|libharfbuzz*.so*|\
    libfontconfig.so*|libfreetype.so*|libfribidi.so*|libgraphene-1.0.so*|libpng16.so*|\
    libpixman-1.so*)
      return 0
      ;;
  esac
  return 1
}

# Build a lookup map of SONAME -> resolved path from `ldd` on the binary.
declare -A LDD_MAP=()
while IFS= read -r line; do
  if [[ "$line" =~ ^[[:space:]]*([^[:space:]]+)[[:space:]]*=\>[[:space:]]*([^[:space:]]+) ]]; then
    soname="$(basename "${BASH_REMATCH[1]}")"
    target="${BASH_REMATCH[2]}"
    if [ "$target" != "not" ] && [ -e "$target" ]; then
      LDD_MAP["$soname"]="$target"
    fi
  fi
done < <(LC_ALL=C ldd "$BIN" 2>/dev/null || true)

declare -A VISITED=()
QUEUE=("$BIN")

while [ "${#QUEUE[@]}" -gt 0 ]; do
  CURRENT="${QUEUE[0]}"
  QUEUE=("${QUEUE[@]:1}")

  # Populate LDD_MAP with any additional transitive resolutions from CURRENT.
  while IFS= read -r line; do
    if [[ "$line" =~ ^[[:space:]]*([^[:space:]]+)[[:space:]]*=\>[[:space:]]*([^[:space:]]+) ]]; then
      soname="$(basename "${BASH_REMATCH[1]}")"
      target="${BASH_REMATCH[2]}"
      if [ "$target" != "not" ] && [ -e "$target" ] && [ -z "${LDD_MAP[$soname]+x}" ]; then
        LDD_MAP["$soname"]="$target"
      fi
    fi
  done < <(LC_ALL=C ldd "$CURRENT" 2>/dev/null || true)

  # Walk ONLY direct DT_NEEDED entries of CURRENT so excluded libraries are not traversed.
  while IFS= read -r needed; do
    [ -z "$needed" ] && continue
    SONAME="$(basename "$needed")"
    if [ -n "${VISITED[$SONAME]+x}" ]; then
      continue
    fi
    VISITED["$SONAME"]=1

    if is_excluded "$SONAME"; then
      continue
    fi

    TARGET="${LDD_MAP[$SONAME]:-}"
    if [ -z "$TARGET" ] && [[ "$needed" == /* ]] && [ -e "$needed" ]; then
      TARGET="$needed"
    fi
    if [ -z "$TARGET" ] || [ ! -e "$TARGET" ]; then
      continue
    fi

    REAL_PATH="$(readlink -f "$TARGET")"
    cp -L "$REAL_PATH" "$DEST/$SONAME"
    chmod 0755 "$DEST/$SONAME"
    QUEUE+=("$REAL_PATH")
  done < <(LC_ALL=C readelf -d "$CURRENT" 2>/dev/null | sed -n 's/.*(NEEDED).*Shared library: \[\([^]]*\)\].*/\1/p')
done

echo "Bundled $(find "$DEST" -maxdepth 1 -type f | wc -l) shared libraries into $DEST"
