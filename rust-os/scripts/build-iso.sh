#!/usr/bin/env bash
# Membangun ISO bootable dari kernel Rust.
#   scripts/build-iso.sh              # BIOS + UEFI
#   scripts/build-iso.sh --bios-only  # hanya BIOS, ISO jauh lebih kecil
set -euo pipefail

BIOS_ONLY=0
[ "${1:-}" = "--bios-only" ] && BIOS_ONLY=1

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LIMINE="$ROOT/third_party/limine"
BUILD="$ROOT/build"
ISO_ROOT="$BUILD/iso_root"
ISO="$BUILD/rust-os.iso"

export PATH="$HOME/.cargo/bin:$PATH"

echo "==> build kernel (release)"
cargo build --release --manifest-path "$ROOT/Cargo.toml" -p rust-os-kernel

KERNEL="$ROOT/target/x86_64-unknown-none/release/rust-os"
[ -f "$KERNEL" ] || { echo "kernel tidak ditemukan: $KERNEL" >&2; exit 1; }

echo "==> siapkan iso_root"
rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/limine" "$ISO_ROOT/EFI/BOOT"

cp "$KERNEL" "$ISO_ROOT/boot/rust-os"
cp "$ROOT/limine.conf" "$ISO_ROOT/boot/limine/limine.conf"
cp "$LIMINE/limine-bios.sys" "$ISO_ROOT/boot/limine/"
cp "$LIMINE/limine-bios-cd.bin" "$ISO_ROOT/boot/limine/"

if [ "$BIOS_ONLY" -eq 1 ]; then
    rmdir "$ISO_ROOT/EFI/BOOT" "$ISO_ROOT/EFI"
    echo "==> buat ISO (El Torito, BIOS saja)"
    xorriso -as mkisofs \
        -b boot/limine/limine-bios-cd.bin \
        -no-emul-boot -boot-load-size 4 -boot-info-table \
        --protective-msdos-label \
        "$ISO_ROOT" -o "$ISO"
else
    cp "$LIMINE/limine-uefi-cd.bin" "$ISO_ROOT/boot/limine/"
    cp "$LIMINE/BOOTX64.EFI" "$ISO_ROOT/EFI/BOOT/BOOTX64.EFI"
    echo "==> buat ISO (El Torito, BIOS + UEFI)"
    xorriso -as mkisofs \
        -b boot/limine/limine-bios-cd.bin \
        -no-emul-boot -boot-load-size 4 -boot-info-table \
        --efi-boot boot/limine/limine-uefi-cd.bin \
        -efi-boot-part --efi-boot-image \
        --protective-msdos-label \
        "$ISO_ROOT" -o "$ISO"
fi

echo "==> pasang stage BIOS hybrid (untuk USB / dd)"
"$LIMINE/limine" bios-install "$ISO"

echo
echo "ISO   : $ISO"
ls -lh "$ISO"
