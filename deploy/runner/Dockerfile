# Runner image (task TH214, K12 Section 2.1, R-772). Build context: the repository root.
#   docker build -f deploy/runner/Dockerfile .
# The container that runs the programs of the bots on the hub, apart from the hub: no secret of
# the hub, no vendor program (BOT-031), its own users. The program `anima-runner` is the binary of
# the crate `crates/anima-runner` (task TH216).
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
RUN cargo build --release --locked --bin anima-runner

FROM debian:bookworm-20261027-slim
# Only what the scripts of the vendors use (BOT-062): git, bash, curl and the archive tools.
# No claude, no codex, no node: the program goes into the volume at the first run that needs it.
#
# Users (K12 Section 2.2): the supervisor 10003, the install user 10004, the login user 10005
# (a sign-in of the hub itself, Section 8.4), and one run user for each slot, 10100 to 10163, each
# with a group of the same number. No user has a shell or a home here.
# The folder of the socket is 10001:10003 2750 as in the hub image, so the named volume gets the
# same owner whichever container Docker makes it from: the hub (user 10001) makes the socket there
# with the group 10003, and a run user is in neither group and cannot open the folder.
RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates git bash curl tar gzip xz-utils coreutils \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 anima \
    && groupadd --gid 10003 anima-runner \
    && groupadd --gid 10004 anima-install \
    && groupadd --gid 10005 anima-login \
    && useradd --uid 10003 --gid 10003 --no-create-home --shell /usr/sbin/nologin anima-runner \
    && useradd --uid 10004 --gid 10004 --no-create-home --shell /usr/sbin/nologin anima-install \
    && useradd --uid 10005 --gid 10005 --no-create-home --shell /usr/sbin/nologin anima-login \
    && for slot in $(seq 10100 10163); do \
        groupadd --gid "$slot" "run$slot" \
        && useradd --uid "$slot" --gid "$slot" --no-create-home --shell /usr/sbin/nologin "run$slot"; \
    done \
    && install -d -o 10001 -g 10003 -m 0750 /run/anima-runner \
    && chmod 2750 /run/anima-runner \
    && install -d -o 10003 -g 10003 -m 0755 /var/lib/anima-runner \
    && install -d -o 10004 -g 10004 -m 0755 /var/lib/anima-runner/programs \
    && install -d -o 10003 -g 10003 -m 1733 /var/lib/anima-runner/work
COPY --from=build /src/target/release/anima-runner /usr/local/bin/anima-runner
# The container starts as root and `anima-runner` changes to 10003 at once, with the three
# capabilities that compose gives it (K12 Section 2.2). It is the only program that does.
USER 0:0
ENTRYPOINT ["anima-runner"]
