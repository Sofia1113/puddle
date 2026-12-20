#!/bin/zsh
# Build a release binary and wrap it in a .app bundle with ad-hoc signing.
set -euo pipefail

cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

APP_NAME="Puddle"
BUNDLE_ID="com.puddle.clipboard"
DIST="dist/$APP_NAME.app"

cargo build --release

mkdir -p "$DIST/Contents/MacOS" "$DIST/Contents/Resources"
cp target/release/puddle "$DIST/Contents/MacOS/$APP_NAME"
chmod +x "$DIST/Contents/MacOS/$APP_NAME"
cp assets/AppIcon.icns "$DIST/Contents/Resources/AppIcon.icns"

cat > "$DIST/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>
    <string>浮鸭 Puddle</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key>
    <string>$APP_NAME</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$DIST"
echo "Built $DIST"
echo "Run: open $DIST"
