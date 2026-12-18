#!/usr/bin/env bash
# Membangun ISO live berbasis Ubuntu 24.04 (noble) dengan tampilan ala Zorin OS.
#
#   sudo ./build.sh              # semua tahap
#   sudo ./build.sh bootstrap    # hanya debootstrap
#   sudo ./build.sh install      # hanya pemasangan paket
#   sudo ./build.sh customize    # hanya branding/tema
#   sudo ./build.sh squashfs     # hanya squashfs
#   sudo ./build.sh iso          # hanya perakitan ISO
#
# Hasil: $WORK/rust-os-remix.iso (default /workspace/build-ubuntu)
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
WORK="${WORK:-/workspace/build-ubuntu}"
ROOT="$WORK/rootfs"
ISO_DIR="$WORK/iso"
OUT="$WORK/rust-os-remix.iso"
SUITE="${SUITE:-noble}"
MIRROR="${MIRROR:-http://archive.ubuntu.com/ubuntu}"

stage="${1:-all}"

run_stage() {
    case "$1" in
        bootstrap) "$HERE/scripts/01-bootstrap.sh" "$ROOT" "$SUITE" "$MIRROR" ;;
        install)   "$HERE/scripts/02-install.sh" "$ROOT" "$HERE" ;;
        customize) "$HERE/scripts/03-customize.sh" "$ROOT" "$HERE" ;;
        squashfs)  "$HERE/scripts/04-squashfs.sh" "$ROOT" "$ISO_DIR" ;;
        iso)       "$HERE/scripts/05-iso.sh" "$ISO_DIR" "$OUT" ;;
        *) echo "tahap tidak dikenal: $1" >&2; exit 1 ;;
    esac
}

mkdir -p "$WORK"

if [ "$stage" = "all" ]; then
    for step in bootstrap install customize squashfs iso; do
        echo "==> $step"
        run_stage "$step"
    done
    echo "==> ISO: $OUT ($(du -h "$OUT" | cut -f1))"
else
    run_stage "$stage"
fi
