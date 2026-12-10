#!/usr/bin/env bash
set -euo pipefail
out=$1
mode=$2
test_tools=${3:-false}
if [[ -n "$(git status --porcelain --untracked-files=all)" || -e os/payload ]]; then
  echo "OS assembly requires a clean checkout with no existing runtime payload." >&2
  exit 1
fi
if [[ "$mode" != signed && "$mode" != unsigned ]]; then
  echo "Unknown OS assembly mode." >&2
  exit 2
fi
# A signed release chooses its version once, before the build: the installed system records it as
# its update floor (/etc/anima-release-version) and the signed package carries the same value.
release_version=()
if [[ "$mode" == signed ]]; then
  release_version=("$(date -u +%Y%m%d%H%M%S)")
fi
os/release/prepare-runtime.sh "${release_version[@]}"
if [[ -n "$(git status --porcelain --untracked-files=all)" ]]; then
  echo "Runtime preparation changed the candidate source." >&2
  exit 1
fi
python3 os/release/generation.py --record-inputs "$out/build-inputs.json"
# Runtime binaries are now in payload; reclaim the disposable runner's Rust build.
rm -rf target
nix --extra-experimental-features 'nix-command flakes' build --no-update-lock-file \
  path:./os#nixosConfigurations.appliance.config.system.build.toplevel --out-link "$out/system" -L
python3 os/release/generation.py "$out/system"
# One system for each set of hardware profiles (OS3-R21, OD-AOS14 A). The ISO holds each of them,
# so they share most store paths and build once. `receipt.py` records each under systems/<set>.
read -r -a sets < <(python3 -c 'import sys; sys.path.insert(0, "os/updates"); from feed import SETS; print(*SETS)')
every=$(python3 -c 'import sys; sys.path.insert(0, "os/updates"); from feed import EVERY; print(EVERY)')
mkdir -p "$out/systems"
for set in "${sets[@]}"; do
  nix --extra-experimental-features 'nix-command flakes' build --no-update-lock-file \
    "path:./os#nixosConfigurations.appliance-$set.config.system.build.toplevel" --out-link "$out/systems/$set" -L
  python3 os/release/generation.py "$out/systems/$set"
done
nix --extra-experimental-features 'nix-command flakes' build --no-update-lock-file \
  path:./os#iso --out-link "$out/iso" -L
cp "$out/iso/iso/anima-os-x86_64.iso" "$out/anima-os-x86_64.iso"
receipt_flags=()
if [[ "$mode" == signed ]]; then
  # Each set has its own signed feed. The system with every profile also signs the legacy feed,
  # which each device installed before the profiles follows.
  for set in "${sets[@]}"; do
    legacy=()
    if [[ "$set" == "$every" ]]; then legacy=(--legacy); fi
    python3 os/updates/package.py "$out/systems/$set" "$out/package" --key "$OS_SIGNING_KEY" \
      --version "${release_version[0]}" --profiles "$set" "${legacy[@]}"
  done
else
  receipt_flags+=(--unsigned)
fi
if [[ "$mode" == signed || "$test_tools" == true ]]; then
  bash os/release/private-access.sh "$out/package"
  receipt_flags+=(--test-tools)
fi
python3 os/release/receipt.py "$out" "${receipt_flags[@]}"
