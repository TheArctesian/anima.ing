#!/bin/sh
# From warp-tech/warpgate@da7a82e tests/images/vnc-server/entrypoint.sh (Apache-2.0, see
# ../NOTICE). Anima changed it in 2026: after the server starts, it draws a background colour and
# starts a terminal, and the server waits in the foreground.
#
# A headless TigerVNC X server on a fixed framebuffer. The security type comes from the
# environment:
#   VNC_SECURITY=None    (default) no sign-in
#   VNC_SECURITY=VncAuth           the VNC password in VNC_PASSWORD
set -e

SECURITY="${VNC_SECURITY:-None}"
echo "vnc-server: SecurityTypes=$SECURITY geometry=${VNC_GEOMETRY:-800x600}" >&2
set -- Xtigervnc :0 \
    -geometry "${VNC_GEOMETRY:-800x600}" \
    -depth 24 \
    -rfbport 5900 \
    -localhost no \
    -AlwaysShared \
    -SecurityTypes "$SECURITY"

if [ "$SECURITY" = "VncAuth" ]; then
    mkdir -p /root/.vnc
    # TigerVNC ships the password tool as `tigervncpasswd`; fall back to `vncpasswd`.
    PW_TOOL="$(command -v tigervncpasswd || command -v vncpasswd || true)"
    [ -n "$PW_TOOL" ] || { echo "no vncpasswd tool found" >&2; exit 1; }
    echo "${VNC_PASSWORD:-123}" | "$PW_TOOL" -f > /root/.vnc/passwd
    chmod 600 /root/.vnc/passwd
    set -- "$@" -rfbauth /root/.vnc/passwd
fi

"$@" &
server=$!
export DISPLAY=:0
for _ in $(seq 50); do xdpyinfo >/dev/null 2>&1 && break; sleep 0.1; done
xsetroot -solid '#2f6f9f'
# No window manager: the terminal has the keyboard while the pointer is over it.
xterm -geometry 100x30+0+0 -bg '#101418' -fg '#e6e6e6' -e bash --norc >/dev/null 2>&1 &
wait "$server"
