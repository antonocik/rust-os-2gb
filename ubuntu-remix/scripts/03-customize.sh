#!/usr/bin/env bash
# Tahap 3: branding, user live, tema, wallpaper, dan initramfs.
set -euo pipefail

ROOT="${1:?rootfs}"
HERE="${2:?direktori ubuntu-remix}"

cleanup() {
    for target in dev/pts dev proc sys; do
        umount -lf "$ROOT/$target" 2>/dev/null || true
    done
}
trap cleanup EXIT

mount --bind /dev "$ROOT/dev" || echo "[warn] /dev tidak bisa di-bind"
mount -t devpts devpts "$ROOT/dev/pts" || echo "[warn] devpts tidak tersedia"
mount -t proc proc "$ROOT/proc" || echo "[warn] proc tidak tersedia"
mount -t sysfs sysfs "$ROOT/sys" || echo "[warn] sysfs tidak tersedia (chroot tetap jalan)"

echo "[customize] branding"
install -m 0644 "$HERE/config/os-release" "$ROOT/etc/os-release"
echo "rustos" > "$ROOT/etc/hostname"
printf '127.0.0.1\tlocalhost\n127.0.1.1\trustos\n' > "$ROOT/etc/hosts"
install -m 0644 "$HERE/config/casper.conf" "$ROOT/etc/casper.conf"

echo "[customize] user live"
for group in netdev plugdev cdrom audio video; do
    chroot "$ROOT" getent group "$group" >/dev/null 2>&1 \
        || chroot "$ROOT" groupadd -r "$group"
done
if ! chroot "$ROOT" id rust >/dev/null 2>&1; then
    chroot "$ROOT" useradd -m -s /bin/bash \
        -G sudo,video,audio,netdev,plugdev,cdrom \
        -c "Rust OS" rust
fi
echo 'rust:rust' | chroot "$ROOT" chpasswd
echo 'root:root' | chroot "$ROOT" chpasswd
echo 'rust ALL=(ALL) NOPASSWD:ALL' > "$ROOT/etc/sudoers.d/90-rust-live"
chmod 0440 "$ROOT/etc/sudoers.d/90-rust-live"

echo "[customize] autologin lightdm"
install -d "$ROOT/etc/lightdm/lightdm.conf.d"
install -m 0644 "$HERE/config/lightdm-autologin.conf" \
    "$ROOT/etc/lightdm/lightdm.conf.d/50-autologin.conf"

echo "[customize] tema dan panel XFCE"
install -d "$ROOT/etc/skel"
cp -a "$HERE/config/skel/." "$ROOT/etc/skel/"
install -d "$ROOT/home/rust"
cp -a "$HERE/config/skel/." "$ROOT/home/rust/"
# uid/gid diambil dari useradd, bukan diasumsikan 1000.
chown -R "$(chroot "$ROOT" id -u rust):$(chroot "$ROOT" id -g rust)" "$ROOT/home/rust"

echo "[customize] wallpaper dan logo"
install -d "$ROOT/usr/share/backgrounds"
python3 "$HERE/assets/make-wallpaper.py" "$ROOT/usr/share/backgrounds/rust-os.png"
install -m 0644 "$HERE/config/logo-rustos.svg" \
    "$ROOT/usr/share/icons/hicolor/scalable/apps/distributor-logo-rustos.svg"

logo_dir="$(mktemp -d)"
python3 "$HERE/assets/make-logo.py" "$logo_dir"
for size in 48 128; do
    for theme in hicolor Papirus-Dark Papirus; do
        target="$ROOT/usr/share/icons/$theme/${size}x${size}/apps"
        [ -d "$target" ] && install -m 0644 "$logo_dir/logo-$size.png" \
            "$target/distributor-logo-rustos.png"
    done
done
rm -rf "$logo_dir"

cat > "$ROOT/usr/local/bin/rustos-wallpaper" <<'EOS'
#!/bin/sh
# Terapkan wallpaper ke semua monitor. xfdesktop membuat properti backdrop saat
# start dan menimpa nilai lama, jadi tunggu ia hidup dulu, baru set dan reload.
image=/usr/share/backgrounds/rust-os.png

set_props() {
    properties=$(xfconf-query -c xfce4-desktop -l 2>/dev/null | grep -E '/last-image$')
    [ -n "$properties" ] || return 1
    for property in $properties; do
        xfconf-query -c xfce4-desktop -p "$property" -s "$image" 2>/dev/null || true
        xfconf-query -c xfce4-desktop -p "${property%/last-image}/image-style" -s 5 2>/dev/null || true
    done
    return 0
}

i=0
while [ $i -lt 40 ]; do
    pgrep -x xfdesktop >/dev/null 2>&1 && break
    i=$((i + 1))
    sleep 0.5
done
if ! pgrep -x xfdesktop >/dev/null 2>&1; then
    setsid xfdesktop >/dev/null 2>&1 &
    sleep 3
fi
sleep 3

if ! set_props; then
    for monitor in monitor0 monitor1 monitor2; do
        for workspace in workspace0 workspace1; do
            base=/backdrop/screen0/$monitor/$workspace
            xfconf-query -c xfce4-desktop -p "$base/last-image" -n -t string -s "$image" 2>/dev/null || true
            xfconf-query -c xfce4-desktop -p "$base/image-style" -n -t int -s 5 2>/dev/null || true
        done
    done
fi

for i in 1 2 3; do
    set_props || true
    xfdesktop --reload >/dev/null 2>&1 || true
    sleep 2
    bad=0
    for property in $(xfconf-query -c xfce4-desktop -l 2>/dev/null | grep -E '/last-image$'); do
        [ "$(xfconf-query -c xfce4-desktop -p "$property" 2>/dev/null)" = "$image" ] || bad=1
    done
    [ $bad -eq 0 ] && break
done
EOS
chmod 0755 "$ROOT/usr/local/bin/rustos-wallpaper"

cat > "$ROOT/usr/local/bin/rustos-info" <<'EOS'
#!/bin/sh
echo "Rust OS Remix 1.2 (basis Ubuntu 24.04 noble)"
echo "kernel : $(uname -r)"
echo "sesi   : ${XDG_CURRENT_DESKTOP:-xfce}"
echo "RAM    : $(free -h | awk '/^Mem:/ {print $2 " total, " $7 " tersedia"}')"
EOS
chmod 0755 "$ROOT/usr/local/bin/rustos-info"

echo "[customize] pemasang (installer)"
install -m 0755 "$HERE/installer/rustos-install" "$ROOT/usr/local/bin/rustos-install"
install -m 0755 "$HERE/installer/rustos-install-gui" "$ROOT/usr/local/bin/rustos-install-gui"
install -m 0644 "$HERE/installer/rustos-install.desktop" \
    "$ROOT/usr/share/applications/rustos-install.desktop"

echo "[customize] cache ikon"
for theme in hicolor Papirus-Dark Papirus; do
    [ -d "$ROOT/usr/share/icons/$theme" ] && \
        chroot "$ROOT" gtk-update-icon-cache -f -q "/usr/share/icons/$theme" || true
done

echo "[customize] matikan casper-md5check"
chroot "$ROOT" systemctl disable casper-md5check.service >/dev/null 2>&1 || true
chroot "$ROOT" systemctl mask casper-md5check.service >/dev/null 2>&1 || true

echo "[customize] bersih-bersih sisa build"
# policy-rc.d dibuat tahap 2 supaya service tidak menyala di chroot. Kalau ikut
# ke ISO, `service X start` di sistem live dan terpasang selalu ditolak (exit 101).
rm -f "$ROOT/usr/sbin/policy-rc.d"

# resolv.conf build berisi DNS host/container. Ganti dengan DNS publik supaya
# tidak bocor dan tetap bisa dipakai sebelum NetworkManager menyambung.
printf 'nameserver 1.1.1.1\nnameserver 8.8.8.8\n' > "$ROOT/etc/resolv.conf"

echo "[customize] locale dan keyboard"
printf 'en_US.UTF-8 UTF-8\n' > "$ROOT/etc/locale.gen"
chroot "$ROOT" locale-gen
printf 'LANG=en_US.UTF-8\n' > "$ROOT/etc/default/locale"
printf 'XKBLAYOUT="us"\nXKBMODEL="pc105"\n' > "$ROOT/etc/default/keyboard"

echo "[customize] initramfs"
chroot "$ROOT" update-initramfs -u -k all

echo "[customize] selesai"
