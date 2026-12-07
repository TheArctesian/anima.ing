#!/bin/sh
# Build the pinned AppImage runtime with the system FUSE 3 fallback (B8t).
set -eu

arch=$1
output=$2
case "$arch" in
    amd64) runtime_arch=x86_64 ;;
    arm64) runtime_arch=aarch64 ;;
    *) echo "Unsupported AppImage runtime architecture: $arch" >&2; exit 1 ;;
esac
case "$output" in /*) ;; *) echo 'AppImage runtime output must be absolute' >&2; exit 1 ;; esac
parts=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' 0
trap 'exit 1' HUP INT TERM
revision=fedfad51acc2860b2916a1eef32ba4a500ff31ef
alpine=alpine:3.21@sha256:bc21487101ae47172509130ee1092cc273a831968d64b617776d1f69c81e42ab

curl -fsSL --retry 3 "https://codeload.github.com/AppImage/type2-runtime/tar.gz/$revision" -o "$scratch/source.tar.gz"
(
    cd "$scratch"
    echo 'e27ea3c837e9c660e1a9a2993b673ae93bbb53077330efba8654031e302d4e8e  source.tar.gz' | sha256sum -c -
)
source=$scratch/source
mkdir "$source"
tar -xzf "$scratch/source.tar.gz" --strip-components=1 -C "$source"
patch -d "$source" -p1 -F0 < "$parts/system-fuse3.patch"
printf '%s\n' "$revision" > "$source/src/runtime/version"
sed "1c\\
FROM $alpine
" "$source/scripts/docker/Dockerfile" > "$scratch/Dockerfile"

docker build --platform "linux/$arch" --iidfile "$scratch/image" -f "$scratch/Dockerfile" "$source"
docker run --rm --platform "linux/$arch" --network none --user "$(id -u):$(id -g)" \
    --mount "type=bind,src=$source,dst=/ws" --workdir /ws \
    "$(cat "$scratch/image")" bash scripts/build-runtime.sh
mkdir -p "$(dirname "$output")"
install -m 755 "$source/out/runtime-$runtime_arch" "$output"
