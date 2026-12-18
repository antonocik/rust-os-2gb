#!/usr/bin/env bash
# Mengunduh bootloader Limine (binary release) ke third_party/limine dan
# membangun tool `limine` untuk bios-install.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${LIMINE_VERSION:-12.12.0}"
DEST="$ROOT/third_party/limine"
ARCHIVE="$(mktemp)"

if [ -x "$DEST/limine" ] && [ -f "$DEST/limine-bios.sys" ]; then
    echo "Limine sudah ada di $DEST"
    exit 0
fi

echo "==> unduh Limine $VERSION"
curl -fsSL \
    "https://github.com/limine-bootloader/limine/releases/download/v${VERSION}/limine-binary.tar.gz" \
    -o "$ARCHIVE"

mkdir -p "$DEST"
tar xzf "$ARCHIVE" -C "$DEST" --strip-components=1
rm -f "$ARCHIVE"

echo "==> build tool limine"
cc -O2 -std=gnu11 "$DEST/limine.c" -o "$DEST/limine"

echo "Limine siap di $DEST"
