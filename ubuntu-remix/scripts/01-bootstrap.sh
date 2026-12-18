#!/usr/bin/env bash
# Tahap 1: membuat rootfs Ubuntu minimal dengan debootstrap.
set -euo pipefail

ROOT="${1:?rootfs}"
SUITE="${2:-noble}"
MIRROR="${3:-http://archive.ubuntu.com/ubuntu}"

if [ -f "$ROOT/etc/os-release" ]; then
    echo "[bootstrap] rootfs sudah ada, dilewati: $ROOT"
    exit 0
fi

echo "[bootstrap] $SUITE dari $MIRROR -> $ROOT"
mkdir -p "$ROOT"
debootstrap \
    --arch=amd64 \
    --variant=minbase \
    --components=main,universe \
    --include=ca-certificates,apt-utils \
    "$SUITE" "$ROOT" "$MIRROR"

echo "[bootstrap] selesai"
