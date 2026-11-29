#!/bin/sh
# Builds the patched PipeWire framebuffer plugin of krfb (LVS-D1) for a krfb older than 24.02,
# which has no portal restore token, and installs it where the daemon looks for it:
# ~/.local/lib/krfb-qtplugins/krfb/framebuffer/pw.so. The krfb user unit that the daemon writes
# then sets QT_PLUGIN_PATH to that folder, and the portal asks for permission only at the first
# start of krfb.
#
# The patch is restore-token.patch beside this file: a back-port of the restore token of krfb
# 24.02 (persist_mode 2, the token kept in krfb's state file). The plugin must be built from the
# same source as the installed krfb, so this script takes the source package of the distribution.
#
# Needs: a deb-src line for the distribution, and the build dependencies of krfb
# (`sudo apt-get build-dep krfb`). Usage: build-restore-plugin.sh [work folder]
set -eu

here=$(cd "$(dirname "$0")" && pwd)
work=${1:-"$HOME/.local/src/krfb-restore"}
plugins=${KRFB_PLUGIN_DIR:-"$HOME/.local/lib/krfb-qtplugins"}

mkdir -p "$work"
cd "$work"
apt-get source krfb
source=$(find . -maxdepth 1 -type d -name 'krfb-*' | sort | tail -n 1)
cd "$source"
patch -p1 --forward < "$here/restore-token.patch"
cmake -S . -B build -DCMAKE_BUILD_TYPE=RelWithDebInfo -DBUILD_TESTING=OFF
cmake --build build --target krfb_framebuffer_pw
install -D -m 0644 build/bin/pw.so "$plugins/krfb/framebuffer/pw.so"
echo "installed $plugins/krfb/framebuffer/pw.so"
