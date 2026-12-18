#!/usr/bin/env bash
# Menjalankan ISO di QEMU. Pemakaian:
#   scripts/run-qemu.sh            # 2 GB RAM, tampil di jendela QEMU
#   MEM=512M scripts/run-qemu.sh   # uji di RAM lebih kecil
#   DISPLAY=none scripts/run-qemu.sh   # headless, konsol lewat serial
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO="$ROOT/build/rust-os.iso"
MEM="${MEM:-2G}"
CPU="${CPU:-max}"
DISPLAY_MODE="${DISPLAY:-gtk}"

[ -f "$ISO" ] || { echo "ISO belum ada. Jalankan scripts/build-iso.sh dulu." >&2; exit 1; }

exec qemu-system-x86_64 \
    -m "$MEM" \
    -cpu "$CPU" \
    -cdrom "$ISO" \
    -boot d \
    -serial stdio \
    -display "$DISPLAY_MODE" \
    -no-reboot
