#!/usr/bin/env bash
# Tahap 5: merakit ISO hybrid (BIOS + UEFI) dengan grub-mkrescue.
set -euo pipefail

ISO_DIR="${1:?direktori iso}"
OUT="${2:?berkas iso}"

mkdir -p "$ISO_DIR/boot/grub" "$ISO_DIR/.disk"

cat > "$ISO_DIR/boot/grub/grub.cfg" <<'EOF'
set timeout=5
set default=0
insmod all_video
insmod gfxterm

menuentry "Rust OS Remix 1.2 — live (basis Ubuntu 24.04)" {
    linux /casper/vmlinuz boot=casper quiet splash loglevel=3 console=tty0 console=ttyS0,115200 ---
    initrd /casper/initrd
}

menuentry "Rust OS Remix — mode grafis aman (nomodeset)" {
    linux /casper/vmlinuz boot=casper nomodeset quiet splash console=tty0 console=ttyS0,115200 ---
    initrd /casper/initrd
}

menuentry "Rust OS Remix — mode teks" {
    linux /casper/vmlinuz boot=casper text nosplash console=tty0 console=ttyS0,115200 ---
    initrd /casper/initrd
}
EOF

printf 'Rust OS Remix 1.2 (basis Ubuntu 24.04 noble) — %s\n' \
    "$(date -u +%Y-%m-%d)" > "$ISO_DIR/.disk/info"

rm -f "$OUT"
echo "[iso] merakit $OUT"
grub-mkrescue -o "$OUT" "$ISO_DIR" -- -volid RUSTOS -quiet 2>/dev/null \
    || grub-mkrescue -o "$OUT" "$ISO_DIR" -- -volid RUSTOS

echo "[iso] selesai: $(du -h "$OUT" | cut -f1)"
