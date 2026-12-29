#!/bin/sh
# Makes the application that holds `anima-microphone`, the one program of Anima that can use the microphone (VOC-041).
# macOS counts a program inside the bundle of Anima as a part of Anima, which has no microphone right. The desktop
# application thus copies this one to a folder of the user and starts it from there.
#
#   microphone-app.sh <program> <folder> <version> [Developer ID identity]
#
# With no identity the signature is ad hoc.
set -eu

PROGRAM=${1:?give the program anima-microphone}
FOLDER=${2:?give the folder of the application}
VERSION=${3:?give the version}
IDENTITY=${4:-}
echo "$VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "microphone-app: the version is not like 0.1.0" >&2; exit 1; }

APP=$FOLDER/AnimaMicrophone.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cp "$PROGRAM" "$APP/Contents/MacOS/anima-microphone"
chmod 755 "$APP/Contents/MacOS/anima-microphone"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>ing.anima.microphone</string>
<key>CFBundleName</key><string>Anima.ing</string>
<key>CFBundleDisplayName</key><string>Anima.ing</string>
<key>CFBundleExecutable</key><string>anima-microphone</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$VERSION</string>
<key>CFBundleVersion</key><string>$VERSION</string>
<key>LSUIElement</key><true/>
<key>NSMicrophoneUsageDescription</key><string>Anima listens only while you hold the key. The audio stays on this Mac.</string>
</dict></plist>
PLIST
RIGHTS=$(mktemp)
trap 'rm -f "$RIGHTS"' EXIT
cat > "$RIGHTS" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>com.apple.security.device.audio-input</key><true/></dict></plist>
PLIST
if [ -n "$IDENTITY" ]; then
    codesign --force --sign "$IDENTITY" --options runtime --timestamp --entitlements "$RIGHTS" "$APP"
else
    codesign --force --sign - --options runtime --entitlements "$RIGHTS" "$APP"
fi
codesign --verify --strict "$APP"
