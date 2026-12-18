#!/usr/bin/env bash
# Tahap 2: memasang paket desktop di dalam chroot.
set -euo pipefail

ROOT="${1:?rootfs}"
HERE="${2:?direktori ubuntu-remix}"

cleanup() {
    for target in dev/pts dev proc sys; do
        umount -lf "$ROOT/$target" 2>/dev/null || true
    done
}
trap cleanup EXIT

install -m 0644 "$HERE/config/sources.list" "$ROOT/etc/apt/sources.list"
install -m 0644 /etc/resolv.conf "$ROOT/etc/resolv.conf"

# Jangan biarkan service jalan saat paket dipasang di chroot.
printf '#!/bin/sh\nexit 101\n' > "$ROOT/usr/sbin/policy-rc.d"
chmod 0755 "$ROOT/usr/sbin/policy-rc.d"

install -d "$ROOT/dev/pts" "$ROOT/dev/shm" "$ROOT/proc" "$ROOT/sys"
mount --bind /dev "$ROOT/dev" || echo "[warn] /dev tidak bisa di-bind"
mount -t devpts devpts "$ROOT/dev/pts" || echo "[warn] devpts tidak tersedia"
mount -t proc proc "$ROOT/proc" || echo "[warn] proc tidak tersedia"
mount -t sysfs sysfs "$ROOT/sys" || echo "[warn] sysfs tidak tersedia (chroot tetap jalan)"

export DEBIAN_FRONTEND=noninteractive
if ! chroot "$ROOT" apt-get update; then
    # resolv.conf host sering menunjuk stub systemd-resolved (127.0.0.53) yang
    # tidak ada di dalam chroot. Pakai DNS publik lalu coba sekali lagi.
    if grep -q '127.0.0.53' "$ROOT/etc/resolv.conf" 2>/dev/null; then
        echo "[warn] DNS chroot menunjuk 127.0.0.53, pakai DNS publik"
        printf 'nameserver 1.1.1.1\nnameserver 8.8.8.8\n' > "$ROOT/etc/resolv.conf"
        chroot "$ROOT" apt-get update
    else
        exit 1
    fi
fi

mapfile -t packages < <(grep -vE '^\s*(#|$)' "$HERE/config/packages.list")
echo "[install] ${#packages[@]} paket"
chroot "$ROOT" apt-get install -y --no-install-recommends "${packages[@]}"

chroot "$ROOT" apt-get clean
rm -rf "$ROOT/var/lib/apt/lists"/*
echo "[install] selesai"
