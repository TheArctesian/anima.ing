#!/bin/sh
# Writes third_party/tailcat: the library package of Tailcat at the version that go.mod requires, with tailcat.patch.
# With --check it writes nothing and fails when the folder is different. It reads the module from the Go module
# cache or, checked against the public checksum database, from the module proxy.
set -eu
cd "$(dirname "$0")"
module=github.com/tailscale/tailcat
version=$(awk -v module="$module" '$1 == module && $2 ~ /^v/ { print $2; exit }' ../go.mod)
[ -n "$version" ] || { echo "tailcat.sh: ../go.mod does not require $module" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
source=$(cd "$work" && GOFLAGS=-mod=mod go mod download -json "$module@$version" | sed -n 's/^\t"Dir": "\(.*\)",*$/\1/p')
[ -d "$source" ] || { echo "tailcat.sh: $module@$version is not in the module cache" >&2; exit 1; }
made="$work/tailcat"
mkdir "$made"
for file in "$source"/*.go; do
  case "$file" in *_test.go) ;; *) cp "$file" "$made/" ;; esac
done
# readme.go embeds README.md; the builds of anima-link read build-tags.txt.
cp "$source/README.md" "$source/LICENSE" "$source/go.mod" "$source/go.sum" "$source/build-tags.txt" "$made/"
chmod -R u+w "$made"
patch -s -d "$made" -p1 <tailcat.patch
if [ "${1:-}" = --check ]; then
  diff -r "$made" tailcat
  exit
fi
rm -rf tailcat
mv "$made" tailcat
