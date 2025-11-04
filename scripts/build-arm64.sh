#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
OUTPUT_DIR="$ROOT_DIR/build"
BINARY_NAME="kurusty"

if [[ "$(uname)" != "Darwin" ]]; then
    echo "Error: This script is for macOS only"
    echo "For Linux builds, use scripts/build.sh"
    exit 1
fi

BUILD_MODE="release"
if [ "$1" = "--debug" ]; then
    BUILD_MODE="debug"
    echo "Building in debug mode..."
else
    echo "Building in release mode..."
fi

TARGET="aarch64-apple-darwin"

echo "Ensuring Rust target $TARGET is installed..."
rustup target add "$TARGET" 2>/dev/null || true

echo "Creating output directory..."
mkdir -p "$OUTPUT_DIR"

cd "$ROOT_DIR"

if [ "$BUILD_MODE" = "release" ]; then
    echo "Building kurusty for $TARGET (release)..."
    cargo build --release --bin kurusty --target "$TARGET"
    cp "target/$TARGET/release/kurusty" "$OUTPUT_DIR/$BINARY_NAME"
else
    echo "Building kurusty for $TARGET (debug)..."
    cargo build --bin kurusty --target "$TARGET"
    cp "target/$TARGET/debug/kurusty" "$OUTPUT_DIR/$BINARY_NAME"
fi

chmod +x "$OUTPUT_DIR/$BINARY_NAME"

echo "Build complete! Binary available at: $OUTPUT_DIR/$BINARY_NAME"
echo ""
echo "Run it with: ./build/kurusty --help"
