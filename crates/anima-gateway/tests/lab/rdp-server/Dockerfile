# The xrdp server of the gateway lab (RA-076). From warp-tech/warpgate@da7a82e
# tests/images/rdp-server/ (Apache-2.0, see ../NOTICE). Anima changed it in 2026: the base image
# is pinned by digest, the packages come from a fixed Debian snapshot at fixed versions, the
# desktop has a terminal and a background colour, and the image has the tools that the tests
# use inside it (xclip, xinput, xdpyinfo, xsetroot, openssl, pgrep).
#
# xrdp + the Xorg backend module (xorgxrdp). The session runs one terminal and no window
# manager: the terminal has the keyboard while the pointer is over it.
FROM debian:bookworm-20261123-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e

# A fixed snapshot: the same packages at each build, also after a point release of Debian.
RUN rm -f /etc/apt/sources.list.d/debian.sources \
    && printf '%s\n' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/20261215T000000Z bookworm main' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian-security/20261215T000000Z bookworm-security main' \
        > /etc/apt/sources.list \
    && apt-get -o Acquire::Retries=5 update \
    && DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
        xrdp=0.9.21.1-1+deb12u3 \
        xorgxrdp=1:0.9.19-1 \
        xterm=379-1 \
        xclip=0.13-2 \
        x11-utils=7.7+5 \
        x11-xserver-utils=7.7+9+b1 \
        xinput=1.6.3-1 \
        xfonts-base=1:1.0.5+nmu1 \
        openssl=3.0.22-1~deb12u2 \
        procps=2:4.0.2-3 \
    && rm -rf /var/lib/apt/lists/*

# Fixed login the RDP tests authenticate with (Warpgate's test account).
RUN useradd -m -s /bin/bash user && echo 'user:123' | chpasswd

# Something to see, to type into and to copy from. When the terminal ends, the session ends.
RUN printf '%s\n' '#!/bin/sh' \
        "xsetroot -solid '#2f6f9f'" \
        "exec xterm -geometry 100x30+0+0 -bg '#101418' -fg '#e6e6e6' -e bash --norc" \
        > /etc/xrdp/startwm.sh \
    && chmod +x /etc/xrdp/startwm.sh

COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh
EXPOSE 3389
ENTRYPOINT ["/entrypoint.sh"]
