#!/usr/bin/env bash

set -euo pipefail

PROJECT_NAME="uwais"
TARGET="x86_64-unknown-linux-gnu"
VERSION="$(grep '^version' Cargo.toml | head -n1 | cut -d '"' -f2)"
PKG_NAME="${PROJECT_NAME}-v${VERSION}-x86_64-linux"
PKG_DIR="dist/${PKG_NAME}"

echo "Building ${PROJECT_NAME} v${VERSION} (${TARGET})..."
cargo build --release --target "${TARGET}"

rm -rf dist
mkdir -p "${PKG_DIR}"
cp "target/${TARGET}/release/${PROJECT_NAME}" "${PKG_DIR}/"

tar -czf "dist/${PKG_NAME}.tar.gz" -C "${PKG_DIR}" .
zip -r "dist/${PKG_NAME}.zip" -j "${PKG_DIR}"
rm -rf "${PKG_DIR}"

(
    cd dist
    sha256sum "${PKG_NAME}.tar.gz" "${PKG_NAME}.zip" > SHA256SUMS-linux.txt
)

echo "Packaged:"
echo "  dist/${PKG_NAME}.tar.gz"
echo "  dist/${PKG_NAME}.zip"
echo "  dist/SHA256SUMS-linux.txt"
