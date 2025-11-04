#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
OUTPUT_DIR="$ROOT_DIR/build"
BINARY_NAME="kurusty"

BUILD_MODE="release"
if [ "$1" = "--debug" ]; then
    BUILD_MODE="debug"
    echo "Building in debug mode..."
else
    echo "Building in release mode..."
fi

echo "Creating output directory..."
mkdir -p "$OUTPUT_DIR"

IMAGE_NAME="kurusty-builder"
IMAGE_TAG="latest"

echo "Building Docker image..."
docker build \
    --build-arg BUILD_MODE="$BUILD_MODE" \
    --target builder \
    -t "${IMAGE_NAME}:${IMAGE_TAG}" \
    -f "$SCRIPT_DIR/Dockerfile" \
    "$ROOT_DIR"

echo "Extracting binary..."
BINARY_PATH="/workspace/target/$BUILD_MODE/kurusty"
CONTAINER_ID=$(docker create "${IMAGE_NAME}:${IMAGE_TAG}" true)
docker cp "$CONTAINER_ID:$BINARY_PATH" "$OUTPUT_DIR/$BINARY_NAME"
docker rm "$CONTAINER_ID" > /dev/null

chmod +x "$OUTPUT_DIR/$BINARY_NAME"

echo "Build complete! Binary available at: $OUTPUT_DIR/$BINARY_NAME"
echo ""
echo "Run it with: ./build/kurusty --help"
