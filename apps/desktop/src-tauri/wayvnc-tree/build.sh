#!/bin/sh
# LVS-012, LVS-018: a private Linux runtime, built on the release's glibc 2.35 baseline.
# Needs Ubuntu 22.04 build packages and deb-src indexes; see README.md.
set -eu
if [ "${ANIMA_WAYVNC_BUILD_ENV:-}" != fixed ]; then
    exec /usr/bin/env -i ANIMA_WAYVNC_BUILD_ENV=fixed PATH=/usr/bin:/bin HOME="${HOME:-/}" \
        ANIMA_BUILD_STEP="${ANIMA_BUILD_STEP:-}" /bin/sh "$0" "$@"
fi
umask 077
HERE=$(cd "$(dirname "$0")" && pwd)
WORK=${1:?give a work folder}
OUT=${2:?give an output folder}
case "$WORK:$OUT" in /*:/*) ;; *) echo 'wayvnc-tree: absolute folders required' >&2; exit 1 ;; esac
[ "$WORK" != / ] && [ "$OUT" != / ] || exit 1
[ "$(uname -s)" = Linux ] || { echo 'wayvnc-tree: Linux only' >&2; exit 1; }
mkdir -p "$WORK"
WORK=$(cd "$WORK" && pwd)
# Source archives have no git history; never use the enclosing Anima checkout's version.
export GIT_CEILING_DIRECTORIES="$WORK"
python3 "$HERE/prepare.py" "$HERE" "$WORK"
PREFIX=$WORK/install
export PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig"
export LD_LIBRARY_PATH="$PREFIX/lib"
export CFLAGS='-O2 -fstack-protector-strong -D_FORTIFY_SOURCE=2'
export LDFLAGS='-Wl,-z,relro,-z,now'
for name in aml neatvnc wayvnc; do
    case "$name" in
    aml) options='-Dexamples=false' ;;
    neatvnc) options='-Djpeg=enabled -Dtls=enabled -Dnettle=enabled -Dgbm=disabled -Dh264=disabled -Dexamples=false -Dbenchmarks=false -Dtests=true' ;;
    wayvnc) options='-Dpam=disabled -Dscreencopy-dmabuf=disabled -Dman-pages=disabled -Dtests=true' ;;
    esac
    rm -rf "$WORK/build-$name"
    # These options are fixed words from this script, never operator input.
    meson setup "$WORK/build-$name" "$WORK/src/$name" --prefix "$PREFIX" --libdir lib \
        --buildtype release --wrap-mode=nodownload -Ddefault_library=shared $options
    ninja -C "$WORK/build-$name" install
    meson test -C "$WORK/build-$name" --print-errorlogs
 done
python3 "$HERE/package.py" "$HERE" "$WORK"
unset LD_LIBRARY_PATH PKG_CONFIG_PATH
python3 "$HERE/verify.py" "$WORK/tree"
if [ -e "$OUT" ] && [ ! -f "$OUT/STAMP" ]; then
    echo 'wayvnc-tree: output exists and is not a tree made by this recipe' >&2; exit 1
fi
rm -rf "$OUT"
mkdir -p "$(dirname "$OUT")"
cp -R "$WORK/tree" "$OUT"
chmod -R u=rwX,go=rX "$OUT"
echo "wayvnc-tree: private runtime in $OUT"
