# Real VNC servers for the gateway to be tried against (RA-076). From burakgon/OpenScreens@0be57b6
# scripts/compat-lab/Dockerfile (MIT, see ../NOTICE). Anima changed it in 2026: the base image is
# pinned by digest, the packages come from a fixed Debian snapshot at fixed versions, and the
# image has xinput and wev, which show the keys that a server holds down.
FROM debian:trixie-20261123-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

ENV DEBIAN_FRONTEND=noninteractive
RUN rm -f /etc/apt/sources.list.d/debian.sources \
    && printf '%s\n' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/20261215T000000Z trixie main' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian-security/20261215T000000Z trixie-security main' \
        > /etc/apt/sources.list \
    && apt-get -o Acquire::Retries=5 update \
    && apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
        tigervnc-standalone-server=1.15.0+dfsg-2.1~deb13u1 \
        tigervnc-tools=1.15.0+dfsg-2.1~deb13u1 \
        x11vnc=0.9.17-1 \
        xvfb=2:21.1.16-1.3+deb13u4 \
        wayvnc=0.9.1-1 \
        sway=1.10.1-2 \
        foot=1.21.0-2 \
        wl-clipboard=2.2.1-2 \
        wev=1.0.0-3 \
        xterm=398-1 \
        xdotool=1:3.20160805.1-5.1 \
        xclip=0.13-4 \
        xinput=1.6.4-1 \
        x11-utils=7.7+7 \
        x11-xserver-utils=7.7+11 \
        xfonts-base=1:1.0.5+nmu1 \
        openssl=3.5.10-1~deb13u1 \
        ca-certificates=20250419+deb13u1 \
        procps=2:4.0.4-9 \
    && rm -rf /var/lib/apt/lists/*

# Someone to sign in as, for the servers that ask for a user name.
RUN useradd --create-home --shell /bin/bash demo \
    && echo 'demo:demo-secret' | chpasswd

COPY start.sh /usr/local/bin/start.sh
RUN chmod +x /usr/local/bin/start.sh
ENTRYPOINT ["/usr/local/bin/start.sh"]
