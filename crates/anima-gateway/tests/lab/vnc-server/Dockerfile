# The TigerVNC server of the gateway lab (RA-076). From warp-tech/warpgate@da7a82e
# tests/images/vnc-server/ (Apache-2.0, see ../NOTICE). Anima changed it in 2026: the base image
# is pinned by digest, the packages come from a fixed Debian snapshot at fixed versions, and the
# desktop has a terminal, a background colour and the tools that the tests use inside it.
FROM debian:bookworm-20261123-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e

# tigervnc-standalone-server provides Xtigervnc; tigervnc-tools provides the password utility
# (tigervncpasswd) used for the VncAuth sign-in.
RUN rm -f /etc/apt/sources.list.d/debian.sources \
    && printf '%s\n' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian/20261215T000000Z bookworm main' \
        'deb [check-valid-until=no] http://snapshot.debian.org/archive/debian-security/20261215T000000Z bookworm-security main' \
        > /etc/apt/sources.list \
    && apt-get -o Acquire::Retries=5 update \
    && DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
        tigervnc-standalone-server=1.12.0+dfsg-8 \
        tigervnc-tools=1.12.0+dfsg-8 \
        xterm=379-1 \
        xclip=0.13-2 \
        x11-utils=7.7+5 \
        x11-xserver-utils=7.7+9+b1 \
        xinput=1.6.3-1 \
        xfonts-base=1:1.0.5+nmu1 \
        procps=2:4.0.2-3 \
    && rm -rf /var/lib/apt/lists/* \
    && (command -v tigervncpasswd || command -v vncpasswd)
COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh
EXPOSE 5900
ENTRYPOINT ["/entrypoint.sh"]
