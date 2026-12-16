#!/bin/sh
set -eu
case "$1-$2" in
    macos-arm64) target=darwin-arm64; digest=eabde74438348b7e4566515eb76a7b575578fd38578189ecbd98586e50c462b5 ;;
    macos-x86_64) target=darwin-amd64; digest=fd04b6a862e146e63d0669d2f94d390e128023a6a0290f25a16f243457d1a4c6 ;;
    linux-x86_64) target=linux-amd64; digest=24cadd90f6907ea0c5786a7dd61a3bfc1aa6b6fd0c4455fcf8737b57f6018f33 ;;
    linux-arm64) target=linux-arm64; digest=4b5430e10694163a03abe0781213a4e1d9120394c21b65edcd6337d1b3a0d505 ;;
    *) exit 1 ;;
esac
bundle=sing-box-1.14.9-$target
archive=$3/archive
if [ -n "${ANIMA_EXIT_ARCHIVE:-}" ]; then
 cp "$ANIMA_EXIT_ARCHIVE" "$archive"
else
 curl -qfsSL --max-time 120 "https://github.com/SagerNet/sing-box/releases/download/v1.14.9/$bundle.tar.gz" -o "$archive"
fi
if command -v shasum >/dev/null; then
 echo "$digest  $archive" | shasum -a 256 -c -
else
 echo "$digest  $archive" | sha256sum -c -
fi
printf %s "$bundle" > "$3/bundle"
