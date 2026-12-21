#!/usr/bin/env bash
# Uji boot otomatis: jalankan ISO headless, kirim beberapa perintah lewat
# serial, lalu periksa output. Keluar dengan status != 0 kalau ada yang gagal.
#
#   scripts/boot-test.sh [memori] [cpu]      contoh: scripts/boot-test.sh 2G max
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO="$ROOT/build/rust-os.iso"
MEM="${1:-2G}"
CPU="${2:-max}"
LOG="$(mktemp)"

[ -f "$ISO" ] || { echo "ISO belum ada. Jalankan scripts/build-iso.sh dulu." >&2; exit 1; }

echo "==> boot $ISO (memori $MEM, cpu $CPU)"
{
    sleep 4
    printf 'help\ninfo\nmem\ncpu\nuptime\nalloc 256\nmem\nrelease\n'
    printf 'ls\ncat /selamat-datang.txt\nwrite /uji.txt halo ramfs\ncat /uji.txt\n'
    printf 'df\ndate\nrand 10\nsleep 50\nrm /uji.txt\n'
    printf 'cp /selamat-datang.txt /salinan.txt\ntree\ncat /salinan.txt\nrm /salinan.txt\nls\n'
    sleep 7
} | timeout 90 qemu-system-x86_64 \
        -m "$MEM" -cpu "$CPU" -cdrom "$ISO" \
        -display none -serial stdio -no-reboot -no-shutdown >"$LOG" 2>&1

failures=0
check() {
    if grep -qF -- "$1" "$LOG"; then
        echo "  PASS  $1"
    else
        echo "  FAIL  $1"
        failures=$((failures + 1))
    fi
}

echo "==> pemeriksaan"
check "boot protocol: Limine"
check "RAM usable"
check "Heap kernel"
check "Timer LAPIC   : aktif"
check "Shell siap"
check "Perintah yang tersedia"
check "alokasi 256 KiB ok"
check "Alokasi uji   : 1 blok"
check "membebaskan 1 blok"
check "dir   /docs"
check "file  /selamat-datang.txt"
check "hidup di RAM"
check "ditulis ke /uji.txt"
check "halo ramfs"
check "ramfs  :"
check "CMOS RTC"
check "tidur 50 ms selesai"
check "1 entri dihapus"
check "byte disalin ke /salinan.txt"
check "berkas di bawah /"
check "perintah.txt"

if [ "$failures" -ne 0 ]; then
    echo
    echo "---- output serial ----"
    cat "$LOG"
    rm -f "$LOG"
    exit 1
fi

echo
echo "semua pemeriksaan lulus ($failures kegagalan)"
rm -f "$LOG"
