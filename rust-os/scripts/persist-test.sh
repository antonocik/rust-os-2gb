#!/usr/bin/env bash
# Uji pengaturan tampilan yang bertahan setelah reboot.
#
# Boot pertama: ubah tema/aksen/wallpaper lewat shell serial, lalu matikan.
# Boot kedua dengan image disk yang sama: pengaturan harus terbaca kembali.
#
#   scripts/persist-test.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO="$ROOT/build/rust-os.iso"
DISK="$(mktemp --suffix=.img)"
LOG1="$(mktemp)"
LOG2="$(mktemp)"

[ -f "$ISO" ] || { echo "ISO belum ada. Jalankan scripts/build-iso.sh dulu." >&2; exit 1; }

truncate -s 8M "$DISK"
cleanup() { rm -f "$DISK" "$LOG1" "$LOG2"; }
trap cleanup EXIT

boot() {
    local log="$1"
    shift
    {
        sleep 4
        printf '%b' "$@"
        sleep 4
    } | timeout 40 qemu-system-x86_64 \
            -m 512M -cpu max -cdrom "$ISO" \
            -drive "file=$DISK,format=raw,if=ide" \
            -display none -serial stdio -no-reboot -no-shutdown >"$log" 2>&1
}

echo "==> boot pertama: ubah pengaturan"
boot "$LOG1" 'theme terang\naccent 4\nwallpaper 2\nsettings\n'

echo "==> boot kedua: pengaturan harus bertahan"
boot "$LOG2" 'settings\n'

failures=0
check() {
    local log="$1" needle="$2"
    if grep -qF -- "$needle" "$log"; then
        echo "  PASS  $needle"
    else
        echo "  FAIL  $needle"
        failures=$((failures + 1))
    fi
}

echo "==> pemeriksaan"
check "$LOG1" "Penyimpanan   : ATA PIO"
check "$LOG1" "Pengaturan    : bawaan"
check "$LOG1" "Pengaturan    : disimpan (tema=terang aksen=Ungu wallpaper=Samudra)"
check "$LOG1" "Tema          : terang"
check "$LOG2" "Pengaturan    : dimuat (tema=terang aksen=Ungu wallpaper=Samudra)"
check "$LOG2" "Aksen         : Ungu"
check "$LOG2" "Wallpaper     : Samudra"

if [ "$failures" -ne 0 ]; then
    echo
    echo "---- serial boot pertama ----"
    cat "$LOG1"
    echo "---- serial boot kedua ----"
    cat "$LOG2"
    exit 1
fi

echo
echo "semua pemeriksaan lulus ($failures kegagalan)"
