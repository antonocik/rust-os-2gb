# Rust OS Remix 1.2 — Ubuntu 24.04 **64-bit** dengan tampilan ala Zorin OS

ISO **64-bit (x86_64 / amd64)** berbasis **Ubuntu 24.04 LTS (noble)**, dengan
desktop XFCE yang ditata seperti Zorin OS: panel bawah dengan logo, menu
aplikasi, wallpaper gradien gelap, tema Arc-Dark, ikon Papirus. Autologin,
tanpa akun online, dan **bisa dipasang permanen ke disk**.

Ini "mesin Ubuntu" yang Anda minta: semua paket, kernel, dan driver berasal dari
arsip Ubuntu, jadi aplikasi Linux biasa bisa dipasang lewat `apt`. Bedanya dengan
Ubuntu biasa hanya pada tampilan, paket bawaan, dan branding.

## Tangkapan layar

| Sesi live (autologin) | Menu aplikasi |
|---|---|
| ![Sesi live](docs/screenshots/desktop.png) | ![Menu](docs/screenshots/menu.png) |

| Beberapa jendela | Pemasang ke disk |
|---|---|
| ![Jendela](docs/screenshots/windows.png) | ![Pemasang](docs/screenshots/installer.png) |

| Sistem terpasang: menu + terminal | Sistem terpasang: berkas bertahan setelah reboot |
|---|---|
| ![Terpasang menu](docs/screenshots/installed-menu.png) | ![Terpasang](docs/screenshots/installed.png) |

| Sistem terpasang lewat jalur UEFI (OVMF) | |
|---|---|
| ![Terpasang UEFI](docs/screenshots/installed-uefi.png) | |

## Arsitektur: 64-bit saja

ISO ini hanya bisa boot di mesin **64-bit** (x86_64/amd64). Ini bukan klaim dari
nama berkas, tetapi diperiksa langsung dari isi ISO:

| Bukti | Hasil |
|---|---|
| Konfigurasi kernel | `CONFIG_64BIT=y`, `CONFIG_X86_64=y` |
| Biner sistem | `ELF64`, machine `62` (x86-64) — mis. `/bin/ls` |
| Pustaka | `/usr/lib/x86_64-linux-gnu/` ada, `/usr/lib/i386-linux-gnu/` tidak ada |
| Bootloader UEFI | `EFI/BOOT/BOOTX64.EFI` |
| Saat boot | `uname -m` → `x86_64` |

Kalau mesin Anda 32-bit (mis. Atom N270/N455, Pentium M), ISO ini tidak akan
boot. Ubuntu 24.04 tidak lagi merilis ISO desktop i386, jadi untuk mesin 32-bit
jalannya adalah Debian 12 i386 + XFCE — beri tahu kalau Anda butuh varian itu.

## Angka nyata

| Ukuran | Nilai |
|---|---|
| Arsitektur | **x86_64 (64-bit)**, boot BIOS dan UEFI x64 |
| ISO | 1,2 GB (`1215250432` byte) |
| RAM terpakai saat idle (XFCE, tanpa aplikasi) | 390–400 MiB dari 1,9 GiB |
| RAM minimum yang diuji | 2 GB |
| Boot di QEMU (emulasi penuh, tanpa KVM) | ~60–90 detik (live), ~90–110 detik (terpasang) |
| Ruang disk setelah dipasang | ~2,2 GB (ext4) + 2 GB swapfile |
| Waktu pemasangan ke disk (QEMU, tanpa KVM) | ~4 menit |
| Kernel | 6.8.0-155-generic |

Pada mesin 2 GB, sesi idle memakai ~400 MB, jadi masih ada ~1,5 GB untuk
aplikasi. Zorin OS Lite (XFCE) memakai ~600–800 MB untuk hal yang sama.

## Yang berbeda dari Ubuntu biasa

- Panel bawah 42 px, tema gelap, tombol `Apps` dengan logo Rust OS
  (whisker menu), pintasan Terminal / File Manager / Pengaturan, tasklist,
  systray, dan jam + tanggal.
- Wallpaper gradien gelap dibuat sendiri (`assets/make-wallpaper.py`), tema
  Arc-Dark, ikon Papirus-Dark, font Ubuntu.
- Autologin sebagai `rust` (kata sandi `rust`, `sudo` tanpa sandi). `root`
  juga aktif dengan sandi `root` — ini sesi live, jangan dipakai untuk data
  penting.
- Tanpa snapd, tanpa telemetri, tanpa `ubuntu-advantage-tools`, tanpa
  `casper-md5check` (pemeriksaan ISO dimatikan supaya tidak ada kegagalan
  palsu saat boot).
- `/etc/os-release` menyebut "Rust OS Remix 1.2 (Ubuntu 24.04 base)";
  `rustos-info` menampilkan versi, kernel, sesi, dan RAM.

## Build

Butuh Linux dengan akses root, `debootstrap`, `squashfs-tools`, `xorriso`,
`mtools`, dan GRUB (`grub-pc-bin`, `grub-efi-amd64-bin`).

```bash
sudo apt install debootstrap squashfs-tools xorriso mtools \
                 grub-pc-bin grub-efi-amd64-bin ubuntu-keyring

sudo ./build.sh                 # semua tahap, hasil di /workspace/build-ubuntu
sudo ./build.sh bootstrap       # 1. debootstrap noble (minbase)
sudo ./build.sh install         # 2. pasang paket desktop
sudo ./build.sh customize       # 3. branding, user, tema, wallpaper, initramfs
sudo ./build.sh squashfs        # 4. kernel + initrd + squashfs
sudo ./build.sh iso             # 5. ISO hybrid BIOS+UEFI
```

`WORK=/path/lain ./build.sh` untuk memindahkan direktori kerja, `MIRROR=...`
untuk memakai mirror lain.

Waktu build: ~10–15 menit kalau paket apt sudah ter-cache. Di container
kosong, debootstrap + unduhan ~800 MB membuat totalnya 30–45 menit.

## Pasang permanen (installer)

ISO ini juga bisa dipasang ke disk. Pemasangnya ada di dalam sesi live: ikon
**Pasang Rust OS** di panel (atau menu `Apps` → *Pasang Rust OS*), dan juga
tersedia di baris perintah.

```bash
sudo rustos-install --gui                       # antarmuka zenity
sudo rustos-install --auto /dev/vda \
     --user demo --password demo --hostname rustos-pc
```

Yang dilakukan pemasang:

1. Mempartisi disk target (MBR untuk BIOS, GPT + ESP untuk UEFI).
2. `mkfs.ext4` untuk root, menyalin isi squashfs dari media live.
3. Menyalin kernel + initrd, lalu memasang GRUB (`grub-install` + `update-grub`).
   Untuk UEFI, entri NVRAM `RustOS` dibuat **dan** salinan cadangan
   `EFI/BOOT/BOOTX64.EFI` ditulis, supaya tetap boot di firmware yang
   mengabaikan entri NVRAM.
4. Membuat user, kata sandi, hostname, autologin, `fstab`, dan swapfile 2 GB.
5. Menghapus sisa-sisa sesi live (user `rust`, konf.casper, pintasan pemasang,
   dan `policy-rc.d` warisan build).

Pemasang menolak masukan yang tidak sah **sebelum** mempartisi: nama pengguna
harus `a-z 0-9 - _` dan diawali huruf/garis bawah, nama komputer tanpa spasi,
kata sandi tanpa `:`, dan target harus disk utuh (bukan partisi seperti
`/dev/vda1`).

Setelah selesai, cabut media live dan boot dari disk. Sistem terpasang bersifat
permanen: paket baru, berkas, dan pengaturan tetap ada setelah reboot.

Kebutuhan: disk kosong minimal 8 GB (diuji pada 12 GB), firmware BIOS atau UEFI,
dan RAM 2 GB. **Peringatan:** semua data di disk target dihapus. Berkas di sesi
live tidak ikut dipindahkan — simpan dulu ke media lain.

## Perbaikan terakhir

ISO ini dibangun ulang setelah audit bug. Yang diperbaiki:

- **Pemasang gagal kalau kata sandi berisi `$`, `"`, atau backtick.** Nilai
  disisipkan ke teks skrip; sekarang lewat environment.
- **GUI pemasang merusak berkas konfigurasi** untuk kata sandi bertanda kutip
  (dan bisa menjalankan perintah saat berkas itu di-`source` root). Sekarang
  ditulis dengan `printf %q`.
- **GUI bisa menghapus berkas konfigurasi sebelum pemasang membacanya**
  (`xfce4-terminal` tidak menunggu). Penghapusan dipindah ke dalam jendela itu.
- **GUI menampilkan disk live sebagai target** dan memakai `--checklist`
  (bisa pilih dua disk). Sekarang `--radiolist` tanpa disk live.
- **`policy-rc.d` ikut ke ISO**, sehingga `service X start` selalu ditolak.
- **`resolv.conf` container ikut ke ISO** (kebocoran DNS build).
- **Semua berkas baru di sistem terpasang mendapat gid 10001** karena direktori
  build bergid 10001 + setgid. Sekarang `mksquashfs -all-root`.
- **`userdel rust` menghapus akun yang baru dibuat** kalau namanya `rust`.
- **Akun baru dapat uid 1001** karena user live dihapus setelah `useradd`.
- **Partisi diterima sebagai target** (`/dev/vda1`) lalu gagal di tengah.
- **Pesan `-Aggressive` yang tidak ada** di `02-Optimize-2GB.ps1`.
- **`dev/pts` tidak dibuat** sebelum `mount -t devpts` di `02-install.sh`.

## Jalankan

```bash
qemu-system-x86_64 -m 2048 -cpu max -cdrom rust-os-remix.iso
```

Atau unduh ISO rilis lalu tulis ke USB:

```bash
curl -LO https://github.com/antonocik/rust-os-2gb/releases/download/remix-v1.2.0/rust-os-remix-1.2-amd64-ubuntu2404.iso
sudo dd if=rust-os-remix-1.2-amd64-ubuntu2404.iso of=/dev/sdX bs=4M status=progress conv=fsync
```

Menu GRUB menyediakan tiga entri: live normal, `nomodeset` untuk GPU bermasalah,
dan mode teks.

## Struktur

```
build.sh                     # orkestrasi lima tahap
scripts/01-bootstrap.sh      # debootstrap noble minbase
scripts/02-install.sh        # apt install di chroot (mount dev/proc/sys)
scripts/03-customize.sh      # branding, user, lightdm, XFCE, wallpaper, initramfs
scripts/04-squashfs.sh       # vmlinuz + initrd ke /casper, squashfs zstd
scripts/05-iso.sh            # grub.cfg, .disk/info, grub-mkrescue
config/packages.list         # daftar paket (tanpa recommends)
config/sources.list          # main/restricted/universe/multiverse
config/os-release            # branding
config/casper.conf           # user live
config/lightdm-autologin.conf
config/skel/.config/...      # panel, tema, wallpaper, autostart (XFCE)
config/logo-rustos.svg       # logo (SVG)
installer/rustos-install     # pemasang permanen (partisi, salin sistem, GRUB)
installer/rustos-install-gui # pembungkus zenity
installer/rustos-install.desktop
assets/make-wallpaper.py     # wallpaper 1920x1080 tanpa dependensi
assets/make-logo.py          # ikon PNG 48/128 px tanpa dependensi
```

## Catatan teknis

- **Panel XFCE ditulis sebagai XML xfconf** (`config/skel/.../xfce4-panel.xml`)
  supaya konfigurasi reproducible, bukan hasil klik manual. Kalau XML rusak,
  panel tidak muncul — verifikasi dengan tangkapan layar QEMU, bukan hanya
  `systemctl status`.
- **Wallpaper butuh penanganan khusus**: `xfdesktop` membuat sendiri properti
  backdrop untuk monitor yang benar-benar ada saat start, dan **menimpa** nilai
  yang ditulis lebih dulu. Jadi `/usr/local/bin/rustos-wallpaper` menunggu
  proses `xfdesktop` hidup, baru menyetel `last-image` untuk semua monitor,
  lalu memanggil `xfdesktop --reload` (set tanpa reload tidak menggambar ulang).
- **Ikon harus PNG**: rootfs minimal tidak punya loader SVG gdk-pixbuf, jadi
  `librsvg2-common` masuk daftar paket dan logo juga disediakan sebagai PNG.
- **`casper-md5check` dimatikan**: ISO ini tidak membawa `md5sum.txt` ala
  Ubuntu, jadi pemeriksaan itu selalu gagal dan menakut-nakuti pengguna.
- **Mount di chroot bersifat opsional**: `02` dan `03` mencoba `dev`, `proc`,
  `sys`; kalau container tidak mengizinkan (mis. `sysfs`), tahap tetap jalan.
- **`policy-rc.d` mengembalikan 101** supaya service tidak menyala saat paket
  dipasang di chroot, lalu **dihapus** di akhir tahap customize. Kalau ikut ke
  image, `service X start` di sistem live dan terpasang selalu ditolak (exit 101).
- **`resolv.conf` build tidak ikut ke image**: tahap customize menggantinya
  dengan DNS publik, jadi DNS container/host tidak bocor ke ISO.
- **Kepemilikan berkas dipaksa `root:root`** (`mksquashfs -all-root`) dan bit
  setgid pada `/` dilepas. Tanpa itu, direktori kerja build yang bergid lain
  membuat semua berkas baru di sistem terpasang mewarisi gid aneh.
- **Nilai pemasang masuk lewat environment**, bukan disisipkan ke teks skrip:
  `rustos-install` menulis skrip setup dengan heredoc terkutip lalu menjalankan
  `chroot ... env RUSTOS_USER=... /bin/bash /tmp/rustos-setup.sh`. Sandi berisi
  `$`, `"`, atau backtick tidak lagi merusak skrip. GUI menulis berkas konfigurasi
  dengan `printf %q`.

## Batasan

- Pemasang menulis **satu sistem saja** ke satu disk: tidak ada dual-boot
  otomatis, tidak ada enkripsi LUKS, dan tidak ada mode "install di samping".
- Pemasangan diuji di **BIOS (SeaBIOS)** dan **UEFI (OVMF)**: pasang ke disk
  kosong 12 GB, boot ulang, login, swap aktif, dan berkas pengguna tetap ada
  setelah reboot. Firmware UEFI asli di luar OVMF belum dicoba.
- Sesi live tidak menyimpan apa pun sampai dipasang ke disk.
- Desktop ini tiruan tata letak Zorin, bukan Zorin OS. Untuk Zorin asli:
  <https://zorin.com/os/>.
- ISO 1,2 GB karena membawa `linux-firmware` penuh (651 MB) supaya Wi-Fi dan
  GPU lama tetap jalan. Kalau butuh ISO kecil, hapus `linux-firmware` dari
  daftar paket — turun ke ~800 MB, tetapi Wi-Fi/GPU tertentu tidak lagi bekerja.

## Hubungan dengan `rust-os/`

Repo ini punya dua OS, pilih sesuai kebutuhan:

| | `rust-os/` (kernel sendiri) | `ubuntu-remix/` (ini) |
|---|---|---|
| Dasar | Rust `no_std` dari nol | Ubuntu 24.04 |
| ISO | 848 KB | 1,2 GB |
| Aplikasi | tidak ada | seluruh repo Ubuntu (`apt`) |
| RAM | 512 MB–2 GB | 2 GB |
| Kegunaan | belajar OS, demo | dipakai sehari-hari |
