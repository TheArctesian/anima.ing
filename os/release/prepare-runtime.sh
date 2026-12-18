#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
# The optional argument is the release version (14 digits, UTC) of a signed release. A local
# preview build passes none, so its installed system has no update floor.
release_version=${1:-}
if [[ -n "$release_version" && ! "$release_version" =~ ^[0-9]{14}$ ]]; then
  echo "The release version must be 14 digits (UTC YYYYMMDDHHMMSS)." >&2
  exit 2
fi
if [[ "$(uname -s)/$(uname -m)" != Linux/x86_64 ]]; then
  echo "AnimaOS runtime payload requires an x86_64 Linux builder." >&2
  exit 1
fi
# A local preview build using the repository's pinned Rust toolchain and lockfile.
# Only explicit runtime sources, binaries and provenance enter the Nix payload.
# R-201 uses the source history, independently of the signed OS update floor.
revision=$(git rev-parse HEAD)
daemon_version=$(sh deploy/bin/commit-version "$revision")
ANIMA_VERSION="$daemon_version" ANIMA_COMMIT="$revision" ANIMA_SOURCE_REVISION="$revision" \
  cargo build --locked --release -p anima-daemon
mkdir -p os/payload
install -m755 target/release/anima-daemon os/payload/anima-daemon
strip os/payload/anima-daemon
if [[ "$(os/payload/anima-daemon --version)" != "anima-daemon $daemon_version" ]]; then
  echo "Packaged daemon version differs from the source commit." >&2
  exit 1
fi
printf '%s\n' "$revision" > os/payload/SOURCE-REVISION
printf '%s\n' "$daemon_version" > os/payload/DAEMON-VERSION
if [[ -n "$release_version" ]]; then
  printf '%s\n' "$release_version" > os/payload/RELEASE-VERSION
fi
sha256sum Cargo.lock > os/payload/CARGO-LOCK-SHA256
sha256sum os/payload/anima-daemon > os/payload/BINARY-SHA256

(cd link && CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o ../os/payload/anima-link ./cmd/anima-link)
(cd link && CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o ../os/payload/anima-exit-router ./cmd/exit-router)
sha256sum link/go.sum > os/payload/GO-SUM-SHA256
sha256sum os/payload/anima-link > os/payload/LINK-BINARY-SHA256

source_payload=os/payload/source
rm -rf -- "$source_payload"
bash os/release/project-sources.sh "$source_payload"
(cd "$source_payload" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > os/payload/SOURCE-SHA256
