# AGENTS.md

Repo berisi tiga hal:

1. Toolkit Windows 11 ringan di root (lihat bagian "Struktur" di bawah).
2. `rust-os/` — OS x86-64 sendiri, ditulis Rust `no_std`, boot lewat Limine.
3. `ubuntu-remix/` — ISO live berbasis Ubuntu 24.04 (XFCE) dengan tampilan
   ala Zorin OS, dibangun dengan debootstrap + squashfs + grub-mkrescue.

Tidak ada binary Microsoft di repo ini.

## Struktur

- `autounattend.xml` — jawaban Setup: bypass cek hardware (`LabConfig`), skip OOBE online, matikan BitLocker otomatis & Reserved Storage. `DiskConfiguration` sengaja tidak diisi.
- `SetupComplete.cmd` — dipanggil Setup sebagai SYSTEM sebelum login pertama; menyalin dan menjalankan kedua skrip.
- `scripts/01-Debloat-Win11.ps1` — appx, fitur opsional, kebijakan (CloudContent/telemetry/Copilot/Recall), scheduled task, OneDrive/Edge opsional.
- `scripts/02-Optimize-2GB.ps1` — tabel `$serviceTuning` (Target vs Default untuk `-Revert`), VBS/HVCI, pagefile, Compact OS, efek visual, pin versi Windows Update.
- `tests/Test-Scripts.ps1` — mengekstrak fungsi asli via AST, mengganti cmdlet Windows dengan stub, lalu menguji perilaku.
- `docs/build-guide.md` — panduan build (NTLite / tiny11 / manual) + troubleshooting.

## Perintah

```bash
# validasi sintaks + logika (lintas platform, butuh pwsh 7)
DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1 pwsh -NoProfile -File tests/Test-Scripts.ps1

# Rust OS: build + uji boot headless
cd rust-os
./scripts/fetch-limine.sh          # sekali saja: Limine 12.12.0 + tool bios-install
./scripts/build-iso.sh             # BIOS+UEFI; --bios-only untuk ISO ~884 KB
./scripts/boot-test.sh 2G max      # exit != 0 kalau ada pemeriksaan gagal
./scripts/boot-test.sh 512M max
./scripts/persist-test.sh          # pengaturan bertahan setelah reboot
```

## Ubuntu Remix (`ubuntu-remix/`)

- Butuh root: `sudo ./build.sh` (atau `bootstrap|install|customize|squashfs|iso`).
  Direktori kerja `WORK` default `/workspace/build-ubuntu`, tidak masuk repo.
- `02` dan `03` memount `dev`, `proc`, `sys` di chroot. Di container `sysfs`
  sering ditolak; skrip harus tetap jalan tanpa itu (`|| echo "[warn] ..."`).
- `policy-rc.d` mengembalikan 101 supaya service tidak menyala saat paket
  dipasang di chroot, lalu **dihapus** di akhir `03` (dan dihapus lagi oleh
  pemasang). Kalau ikut ke image, `service X start` di live dan sistem
  terpasang selalu gagal dengan exit 101.
- `resolv.conf` yang dipakai `apt` di chroot berisi DNS container; `03`
  menimpanya dengan DNS publik supaya tidak bocor ke ISO.
- `mksquashfs -all-root` wajib. Direktori kerja build di container biasanya
  bergid 10001 dan ber-setgid; tanpa `-all-root` semua berkas baru di sistem
  terpasang mewarisi gid itu. `chmod 0755` juga tidak melepas setgid di
  filesystem container — pakai `chmod g-s`.
- Panel dan tema ditulis sebagai XML xfconf di `config/skel/`; jangan
  mengandalkan klik manual karena tidak reproducible. Verifikasi dengan
  tangkapan layar QEMU (`screendump`), karena `systemctl status` bisa hijau
  padahal panel tidak tampil.
- Ikon harus PNG: rootfs minimal tidak punya loader SVG gdk-pixbuf. Logo
  disediakan sebagai PNG (`assets/make-logo.py`) dan SVG.
- Wallpaper disetel saat login lewat `/usr/local/bin/rustos-wallpaper`
  (autostart), karena nama monitor berbeda tiap mesin. `xfdesktop` membuat
  properti backdrop untuk monitor asli saat start dan **menimpa** nilai lama,
  jadi skrip harus menunggu prosesnya hidup, baru menulis properti dan
  `xfdesktop --reload`. Menulis properti sebelum `xfdesktop` jalan berakhir
  dengan wallpaper default (`xfce-shapes.svg`, gambar tikus).
- Pemasang permanen ada di `installer/` dan dipasang ke `/usr/local/bin`.
  `grub-install` disediakan paket **`grub2-common`**, bukan `grub-common`
  (nama paket yang mudah tertukar di Ubuntu 24.04).
- Skrip setup untuk sistem terpasang ditulis dengan heredoc **terkutip**
  (`<<'EOS'`) dan nilainya masuk lewat environment:
  `chroot ... env RUSTOS_USER=... /bin/bash /tmp/rustos-setup.sh`. Jangan
  menyisipkan sandi ke teks skrip — sandi berisi `$`, `"`, atau backtick akan
  merusak skrip (dulu: "unexpected EOF while looking for matching"). GUI
  menulis berkas konfigurasi dengan `printf %q`.
- `xfce4-terminal` tidak menunggu perintahnya selesai. Jangan menghapus berkas
  konfigurasi pemasang setelah memanggilnya; hapus dari dalam perintah terminal.
- UEFI: `grub-install` membuat entri NVRAM `RustOS`, tetapi firmware bisa
  mengabaikannya. Salin juga `grubx64.efi` ke `EFI/BOOT/BOOTX64.EFI` (sudah
  dilakukan pemasang) dan uji dengan OVMF
  (`-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd`).
- Uji pemasangan end-to-end: `truncate -s 12G disk.img`, boot ISO di QEMU
  dengan disk itu, jalankan `rustos-install --auto /dev/vda ...`, lalu boot
  ulang **tanpa** CD dan periksa `findmnt /`, `free -h`, dan satu berkas uji
  yang harus bertahan setelah reboot.
- `casper-md5check` dimatikan: ISO ini tidak membawa `md5sum.txt` ala Ubuntu.
- ISO hasil ~1,2 GB karena `linux-firmware` penuh. Jangan tambahkan
  `--no-install-recommends` untuk paket yang butuh recommends (mis. driver
  Xorg), cukup daftarkan eksplisit di `config/packages.list`.

## Rust OS (`rust-os/`)

- Toolchain: `rust-toolchain.toml` mengunci **nightly** + target
  `x86_64-unknown-none`. Crate `x86_64` 0.15 mengaktifkan
  `feature(abi_x86_interrupt)` lewat default feature `nightly`, jadi stable
  tidak bisa dipakai.
- Request Limine **wajib** berada di section `.limine_reqs*` dan diurutkan
  linker script. Bootloader berhenti memindai saat menemukan end marker; kalau
  rustc yang menentukan urutan, base revision tidak terbaca dan protokol turun
  ke revisi 0.
- Jangan menaruh array besar di `.bss` (mis. heap statis): linker membuatnya
  ikut sebagai bagian file sehingga kernel/ISO membengkak. Ambil memori dari
  memory map + HHDM saat runtime.
- Tanpa page table sendiri, MMIO (IOAPIC, LAPIC xAPIC) tidak bisa diakses.
- `settings` adalah satu-satunya sumber kebenaran tema/aksen/wallpaper. Jangan
  menyimpan salinan di `Desktop`; baca lewat `settings::get()` supaya perubahan
  dari shell dan dari GUI tidak saling menimpa.
- Sektor 1 disk ATA menyimpan pengaturan sebagai magic `RUSTOS01` + `VERSION` +
  checksum. Kalau layout berubah, naikkan `VERSION` di `settings.rs` supaya
  sektor lama dibuang, bukan dibaca sebagai sampah.
- Disk ATA di-polling (tanpa IRQ14, karena belum ada IOAPIC). Jangan menambah
  pembacaan port 0x1F0-0x1F7 di tempat lain.
  Karena itu timer memakai x2APIC (MSR) dan keyboard di-polling.
- Setiap perubahan pada boot path harus diverifikasi dengan
  `./scripts/boot-test.sh`, bukan hanya `cargo build`.
- Urutan init di `main.rs` penting: **heap dulu, baru konsol**. Konsol
  menyimpan isinya sebagai `Vec<Cell>` (grid 80x24); kalau `console::init()`
  dipanggil sebelum `allocator::init()`, alokasi gagal dan konsol jadi 0x0
  (hanya serial yang jalan).
- Desktop menggambar ke backbuffer 4 MB (`surface.rs`) lalu satu blit ke
  framebuffer (`framebuffer::Display::blit`). Jangan menggambar langsung ke
  framebuffer untuk elemen yang bergerak — sisa gambar tidak akan terhapus.
- `mouse::poll()` menyedot semua byte controller PS/2: byte keyboard
  diteruskan ke `keyboard::handle_scancode`, byte mouse dirakit jadi paket.
  Jangan menambah pembacaan port 0x60 di tempat lain.
- Perubahan GUI tidak terlihat di `boot-test.sh` (hanya serial). Verifikasi
  dengan QEMU + `screendump` lewat monitor socket, lalu lihat PNG-nya.
  Catatan: dengan `-display none`, screendump **pertama** setelah boot bisa
  hitam karena surface VGA belum di-refresh; buang satu dump pemanasan dulu.
  `sendkey` bekerja, `mouse_button` lewat monitor tidak selalu sampai ke guest —
  jangan jadikan itu satu-satunya cara menguji klik.
- `serial::send` punya batas tunggu dan membuang byte kalau UART tidak siap.
  Jangan mengembalikannya jadi loop tanpa batas: dengan `-serial unix:...`
  yang tidak dibaca, kernel membeku di tengah boot.
- ramfs (`fs.rs`) memakai `BTreeMap<String, Node>` di balik `Mutex`, batas
  `MAX_ENTRIES = 64` dan `MAX_BYTES = 2 MiB`. Semua path lewat
  `fs::normalize` supaya `//`, `.`, dan `..` tidak membuat entri hantu.
- Setiap perintah shell baru harus ditambahkan ke `help()` **dan** ke
  `scripts/boot-test.sh`, karena tes itulah bukti fitur benar-benar jalan.
- Dokumentasi dan komentar dalam bahasa Indonesia.

Skrip hanya berjalan penuh di Windows; di Linux tidak ada `Get-CimInstance`, `Get-AppxPackage`, atau provider registry. Karena itu setiap fungsi baru harus bisa diuji dengan stub.

## Aturan

- Target kompatibilitas: **Windows PowerShell 5.1** (bawaan Windows 11). Jangan pakai sintaks khusus PS7 (`??`, `-Parallel`, ternary).
- Jangan menyentuh `wuauserv`, `WinDefend`, `SecurityHealthService`, `mpssvc`. Optimasi boleh agresif, keamanan dasar tidak.
- Setiap aksi destruktif harus lewat `Invoke-Action` supaya `-DryRun` benar-benar tidak mengubah apa pun.
- Setiap tweak service/sistem harus punya pasangan `-Revert` di `$serviceTuning.Default` atau blok `if ($Revert)`.
- Tweak per-user ditulis lewat `Set-RegValueForUsers` (HKCU + hive profil `Default`), karena `SetupComplete.cmd` berjalan sebagai SYSTEM.
- Dokumentasi dan komentar dalam bahasa Indonesia; komentar hanya untuk hal yang tidak jelas dari kode.

## Agent skills

### Issue tracker

Issue dan spec ada di GitHub Issues repo ini, dikelola lewat CLI `gh`. Lihat `docs/agents/issue-tracker.md`.

### Triage labels

Lima peran triage dengan label bawaan (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). Lihat `docs/agents/triage-labels.md`.

### Domain docs

Satu konteks: `GLOSSARY.md` di root dan ADR di `docs/adr/`. Lihat `docs/agents/domain.md`.
