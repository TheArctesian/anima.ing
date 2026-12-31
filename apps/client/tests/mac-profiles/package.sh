#!/bin/sh
# Run from apps/client. Build only, do not start the fixture.
set -eu
test "$(uname -s)" = Darwin
fixture=tests/mac-profiles
out=$(mktemp -d "${TMPDIR:-/tmp}/profiles-fixture.XXXXXXXX")
contents="$out/ProfilesFixture.app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
node_modules/.bin/svelte-kit sync
node_modules/.bin/vite build --config "$fixture/vite.config.ts" --outDir "$contents/Resources"
cp "$fixture/index.html" "$contents/Resources/"
cat >"$contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>invalid.profiles.fixture</string>
<key>CFBundleExecutable</key><string>ProfilesFixture</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleName</key><string>ProfilesFixture</string>
<key>CFBundleVersion</key><string>1</string>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
swiftc -j 1 "$fixture/main.swift" "$fixture/SelfTest.swift" -o "$contents/MacOS/ProfilesFixture"
test -s "$contents/Resources/app.css"
test -s "$contents/Resources/app.js"
git rev-parse HEAD > "$out/revision.txt"
git status --porcelain -- . > "$out/client-status.txt"
(cd "$contents" && shasum -a 256 Info.plist MacOS/ProfilesFixture Resources/*) > "$out/sha256.txt"
printf '%s\n' "$out"
