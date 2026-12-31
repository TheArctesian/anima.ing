#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
destination="${1:?Pass the projected source directory}"
mkdir -p "$destination/crates"
cp "$root"/{Cargo.toml,Cargo.lock,rust-toolchain.toml} "$destination/"
crates=(
  anima-applications anima-osd anima-os-session anima-os-update anima-os-install
  anima-os-maintenance anima-os-execution anima-os-storage anima-os-hardware
  anima-os-backup anima-os-bring-over anima-os-disks anima-os-folders anima-os-jobs
  anima-os-sharing
  agent-threads anima-applications-wire compose-rules daemon-core oci-artifact
  power redaction remote-login
)
for crate in "${crates[@]}"; do
  source="$root/crates/$crate"
  target="$destination/crates/$crate"
  mkdir -p "$target"
  cp "$source/Cargo.toml" "$target/"
  cp -R "$source/src" "$target/"
  for folder in tests samples; do
    if [[ -d "$source/$folder" ]]; then
      cp -R "$source/$folder" "$target/"
    fi
  done
done
# The hardware crate's Nix build copies the profile modules for its tests.
mkdir -p "$destination/os/profiles"
cp "$root"/os/profiles/*.nix "$destination/os/profiles/"
