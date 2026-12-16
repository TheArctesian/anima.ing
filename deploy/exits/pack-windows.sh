#!/bin/sh
# Produce the offline service kit alongside the desktop release.
set -eu
cd "$(dirname "$0")/../../link"
dir=bin/windows-exit
mkdir -p "$dir"
cp ../deploy/exits/install-windows.ps1 "$dir/"
for arch in amd64 arm64; do
  CGO_ENABLED=0 GOOS=windows GOARCH=$arch go build -trimpath -ldflags="-s -w" -o "$dir/router-$arch.exe" ./cmd/exit-router
  file=sing-box-1.14.9-windows-$arch.zip
  curl -qfsSL --max-time 120 "https://github.com/SagerNet/sing-box/releases/download/v1.14.9/$file" -o "$dir/$file"
  digest=$(awk -v key="$arch" '$1==key {print $3}' "$dir/install-windows.ps1" | tr -d "'")
  echo "$digest  $dir/$file" | shasum -a 256 -c -
done
(cd "$dir"; shasum -a 256 router-*.exe > SHA256SUMS)
