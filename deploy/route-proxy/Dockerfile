# Route proxy image (task H21, R-747). Build context: the repository root.
#   docker build -f deploy/route-proxy/Dockerfile .
# A process apart from the hub: it reaches the hub only through the socket in the volume
# `routes_socket` (SF-231, SF-329), as user 10002 in the group of the hub.
FROM rust:1.100.0-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
# Workspace members: cargo reads their manifests, but builds nothing of them here.
COPY apps/desktop/src-tauri ./apps/desktop/src-tauri
COPY apps/desktop/keyboard ./apps/desktop/keyboard
COPY apps/desktop/account-session ./apps/desktop/account-session
COPY apps/desktop/runner ./apps/desktop/runner
COPY apps/desktop/haptics ./apps/desktop/haptics
COPY apps/desktop/remote-display ./apps/desktop/remote-display
COPY apps/desktop/phone-name ./apps/desktop/phone-name
COPY apps/desktop/workspace-preview ./apps/desktop/workspace-preview
RUN cargo build --release --locked --bin anima-route-proxy

FROM debian:bookworm-20261027-slim
# The folder of the socket, 10001:10001 0750 as in the hub image, so the named volume gets the
# same owner whichever container Docker makes it from.
RUN groupadd --gid 10001 anima \
    && useradd --uid 10002 --gid 10001 --no-create-home --shell /usr/sbin/nologin anima-routes \
    && install -d -o 10001 -g 10001 -m 0750 /run/anima-routes
COPY --from=build /src/target/release/anima-route-proxy /usr/local/bin/anima-route-proxy
USER 10002:10001
ENTRYPOINT ["anima-route-proxy"]
