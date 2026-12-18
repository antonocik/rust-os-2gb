#!/usr/bin/env bash
# Tahap 4: kernel + initrd ke /casper dan squashfs rootfs.
set -euo pipefail

ROOT="${1:?rootfs}"
ISO_DIR="${2:?direktori iso}"

mkdir -p "$ISO_DIR/casper"

kernel="$(find "$ROOT/boot" -maxdepth 1 -name 'vmlinuz-*' -printf '%p\n' | sort -V | tail -1)"
initrd="$(find "$ROOT/boot" -maxdepth 1 -name 'initrd.img-*' -printf '%p\n' | sort -V | tail -1)"
if [ -z "$kernel" ] || [ -z "$initrd" ]; then
    echo "kernel/initrd tidak ditemukan di $ROOT/boot" >&2
    exit 1
fi

echo "[squashfs] kernel: $kernel"
echo "[squashfs] initrd: $initrd"
cp "$kernel" "$ISO_DIR/casper/vmlinuz"
cp "$initrd" "$ISO_DIR/casper/initrd"

# Root direktori bisa saja diwarisi gid/setgid dari direktori kerja build. Kalau
# itu ikut ke image, semua berkas baru di sistem terpasang dapat gid aneh.
chown 0:0 "$ROOT"
# chmod 0755 saja tidak selalu melepas bit setgid di filesystem container,
# jadi lepas eksplisit dengan g-s.
chmod g-s "$ROOT" 2>/dev/null || true
chmod 0755 "$ROOT"

echo "[squashfs] memadatkan rootfs (zstd)"
rm -f "$ISO_DIR/casper/filesystem.squashfs"
mksquashfs "$ROOT" "$ISO_DIR/casper/filesystem.squashfs" \
    -comp zstd -Xcompression-level 12 \
    -all-root -noappend -e boot -no-progress

du -sx --block-size=1 "$ROOT" | cut -f1 > "$ISO_DIR/casper/filesystem.size"
echo "[squashfs] selesai: $(du -h "$ISO_DIR/casper/filesystem.squashfs" | cut -f1)"
