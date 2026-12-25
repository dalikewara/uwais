#!/usr/bin/env bash

set -euo pipefail

PROJECT_NAME="uwais"
TARGET="x86_64-apple-darwin"
VERSION="$(grep '^version' Cargo.toml | head -n1 | cut -d '"' -f2)"
NAME="${PROJECT_NAME}-v${VERSION}-x86_64-macos"

echo "Building ${PROJECT_NAME} v${VERSION} (${TARGET})..."
cargo build --release --target "${TARGET}"

rm -rf dist
mkdir -p dist
cp "target/${TARGET}/release/${PROJECT_NAME}" "dist/${NAME}"

(
    cd dist
    zip "${NAME}.zip" "${NAME}"
    tar -czf "${NAME}.tar.gz" "${NAME}"
    rm -f "${NAME}"
)

echo "Packaged:"
echo "  dist/${NAME}.zip"
echo "  dist/${NAME}.tar.gz"
