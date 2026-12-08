# The programs of a hub of the pool, for the load test only. Build context: the repository root.
#   docker build -f docs/research/hosting/hub-load-test/Dockerfile -t anima-loadtest-hub:local .
# The pool runs these programs in one system container under `anima-local-hub run` (HMD-011).
# This image has the same programs and layout under /opt/anima. It does not serve the web client.
FROM rust:1.100.0-trixie AS build
RUN apt-get update \
    && apt-get install --no-install-recommends -y bison flex patchelf zlib1g-dev perl curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=golang:1.27.4-trixie /usr/local/go /usr/local/go
ENV PATH=/usr/local/cargo/bin:/usr/local/go/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
WORKDIR /src
COPY . .
# Two steps: the hub crate alone needs more memory than a small Docker VM has with many jobs.
RUN cargo build --release --locked \
    --bin anima-gateway --bin anima-database --bin anima-local-hub --bin anima-daemon
RUN cargo build --release --locked --jobs 2 --bin anima-hub
RUN cd link && go mod download github.com/tailscale/tailcat \
    && tags=$(tr '\n' ',' <"$(go list -m -f '{{.Dir}}' github.com/tailscale/tailcat)/build-tags.txt" | sed 's/,$//') \
    && go build -trimpath -ldflags="-s -w" -tags "$tags" -o /out/anima-link ./cmd/anima-link
RUN sh apps/desktop/src-tauri/database-tree/build.sh linux /work/database-tree /out/database-tree

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates curl iproute2 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --user-group --home-dir /var/lib/anima --no-create-home --shell /usr/sbin/nologin anima \
    && install -d -o anima -g anima -m 0700 /var/lib/anima /run/anima \
    && install -d -o root -g anima -m 0750 /etc/anima
COPY --from=build /src/target/release/anima-hub /src/target/release/anima-gateway \
    /src/target/release/anima-database /src/target/release/anima-local-hub \
    /src/target/release/anima-daemon /opt/anima/bin/
COPY --from=build /out/anima-link /opt/anima/bin/anima-link
COPY --from=build /out/database-tree /opt/anima/database-tree
