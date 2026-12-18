# AGENTS.md

Repo berisi dua hal:

1. Toolkit Windows 11 ringan di root (lihat bagian "Struktur" di bawah).
2. `rust-os/` — OS x86-64 sendiri, ditulis Rust `no_std`, boot lewat Limine.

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
./scripts/build-iso.sh             # BIOS+UEFI; --bios-only untuk ISO ~828 KB
./scripts/boot-test.sh 2G max      # exit != 0 kalau ada pemeriksaan gagal
./scripts/boot-test.sh 512M max
```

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
- Dokumentasi dan komentar dalam bahasa Indonesia.

Skrip hanya berjalan penuh di Windows; di Linux tidak ada `Get-CimInstance`, `Get-AppxPackage`, atau provider registry. Karena itu setiap fungsi baru harus bisa diuji dengan stub.

## Aturan

- Target kompatibilitas: **Windows PowerShell 5.1** (bawaan Windows 11). Jangan pakai sintaks khusus PS7 (`??`, `-Parallel`, ternary).
- Jangan menyentuh `wuauserv`, `WinDefend`, `SecurityHealthService`, `mpssvc`. Optimasi boleh agresif, keamanan dasar tidak.
- Setiap aksi destruktif harus lewat `Invoke-Action` supaya `-DryRun` benar-benar tidak mengubah apa pun.
- Setiap tweak service/sistem harus punya pasangan `-Revert` di `$serviceTuning.Default` atau blok `if ($Revert)`.
- Tweak per-user ditulis lewat `Set-RegValueForUsers` (HKCU + hive profil `Default`), karena `SetupComplete.cmd` berjalan sebagai SYSTEM.
- Dokumentasi dan komentar dalam bahasa Indonesia; komentar hanya untuk hal yang tidak jelas dari kode.
