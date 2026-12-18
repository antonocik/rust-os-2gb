# Rust OS — OS kecil berbahasa Rust untuk mesin RAM kecil

Kernel x86-64 yang ditulis dari nol dengan Rust (`no_std`), boot lewat
[Limine](https://github.com/limine-bootloader/limine), dan berjalan nyata di QEMU
maupun PC biasa. Dibuat karena permintaan "OS yang jalan di RAM 2 GB dengan ISO
kecil" tidak mungkin dipenuhi dengan Windows 11 — Windows 11 x64 saja sudah
memakai 2,5–3,5 GB saat idle, dan ISO-nya milik Microsoft.

Ini **bukan** Windows dan tidak bisa menjalankan aplikasi Windows. Ini OS
sendiri: boot, kelola memori, tangani interrupt, dan punya shell.

## Angka nyata

| Artefak | Ukuran |
|---|---|
| Kernel ELF (`rust-os`) | 82 KB |
| ISO BIOS saja | **828 KB** |
| ISO BIOS + UEFI | 4,3 MB (3 MB di antaranya image El Torito UEFI bawaan Limine) |

| Uji | Hasil |
|---|---|
| RAM 2 GB | boot + shell jalan, heap 16 MB, semua perintah OK |
| RAM 512 MB | boot + shell jalan, semua perintah OK |
| Timer | LAPIC ~100 Hz (dikalibrasi otomatis) |
| Page fault | handler melaporkan CR2/RIP/RSP lalu halt |

## Fitur

- **Boot**: Limine (base revision 5), BIOS dan UEFI, ISO hybrid.
- **Konsol**: framebuffer linear (32/24/16 bpp) dengan font 8×8 diskalakan 2×,
  dicerminkan ke serial COM1 115200 8N1.
- **Memori**: ringkasan memory map, heap 16 MiB diambil dari region *usable*
  terbesar dan diakses lewat HHDM, allocator `linked_list_allocator`.
- **CPU**: GDT + TSS, IDT, handler page fault / GPF / invalid opcode /
  double fault (dengan IST), timer LAPIC lewat x2APIC, uptime dari TSC.
- **Input**: keyboard PS/2 (polling) dan serial COM1, dengan line editing
  (backspace, echo).
- **Shell**: `help`, `info`, `mem`, `map`, `cpu`, `uptime`, `alloc`, `release`,
  `echo`, `clear`, `crash`, `reboot`, `halt`.

## Prasyarat

```bash
# Rust nightly + target bare-metal
rustup toolchain install nightly --profile minimal --target x86_64-unknown-none

# alat build dan uji
sudo apt install qemu-system-x86 xorriso mtools build-essential curl
```

`rust-toolchain.toml` sudah mengunci channel nightly dan target, jadi `cargo`
akan memakai toolchain yang benar otomatis.

## Build

```bash
cd rust-os

./scripts/fetch-limine.sh      # unduh Limine 12.12.0 + build tool bios-install
./scripts/build-iso.sh         # ISO BIOS + UEFI  -> build/rust-os.iso
./scripts/build-iso.sh --bios-only   # ISO BIOS saja (~828 KB)
```

## Jalankan

```bash
./scripts/run-qemu.sh                 # 2 GB RAM, jendela QEMU
MEM=512M ./scripts/run-qemu.sh        # uji di RAM lebih kecil
DISPLAY=none ./scripts/run-qemu.sh    # headless, konsol di serial
```

Di QEMU, keyboard masuk ke jendela QEMU (PS/2). Kalau memakai `DISPLAY=none`,
ketik perintah di terminal — input serial dibaca shell.

## Uji otomatis

```bash
./scripts/boot-test.sh 2G max     # boot headless, kirim perintah, periksa output
./scripts/boot-test.sh 512M max
```

Skrip mengembalikan status ≠ 0 kalau ada pemeriksaan yang gagal, dan mencetak
seluruh output serial saat gagal.

## Struktur

```
Cargo.toml                 # workspace + profil rilis (LTO, opt-level=z, strip)
rust-toolchain.toml        # nightly + target x86_64-unknown-none
.cargo/config.toml         # target default
limine.conf                # entri boot
kernel/
  build.rs                 # meneruskan linker.ld ke linker
  linker.ld                # higher-half 0xffffffff80000000 + section request
  src/main.rs              # entry point, panic handler
  src/limine.rs            # protokol Limine: request/response, HHDM, memmap
  src/framebuffer.rs       # tulis pixel, fill, scroll
  src/console.rs           # konsol teks + font + cermin ke serial
  src/serial.rs            # driver 16550 (COM1)
  src/memory.rs            # ringkasan dan tabel memory map
  src/allocator.rs         # heap dari region usable + HHDM
  src/gdt.rs               # GDT + TSS (IST double fault)
  src/interrupts.rs        # IDT, exception, timer, kalibrasi
  src/apic.rs              # x2APIC: ID, EOI, LVT timer (via MSR)
  src/timer.rs             # kalibrasi TSC + uptime
  src/keyboard.rs          # PS/2 scancode set 1 + antrian SPSC
  src/shell.rs             # shell interaktif
scripts/                   # fetch-limine, build-iso, run-qemu, boot-test
```

## Keputusan teknis yang perlu diketahui

- **Request Limine ditaruh di section sendiri** (`.limine_reqs_start`,
  `.limine_reqs`, `.limine_reqs_end`) dan diurutkan lewat linker script.
  Bootloader berhenti memindai saat menemukan *end marker*; kalau urutannya
  acak (seperti kalau dibiarkan ke rustc), tag base revision tidak terbaca dan
  protokol turun ke revisi 0.
- **Heap tidak memakai array statis besar.** Array `.bss` 16 MB membuat file
  ELF (dan ISO) ikut membengkak, jadi heap diambil dari memory map saat runtime.
- **Timer memakai x2APIC, bukan PIC/PIT.** Limine mem-mask semua entri IOAPIC
  dan HHDM tidak memetakan halaman MMIO LAPIC/IOAPIC, jadi jalur klasik
  PIC → IOAPIC tidak bisa dipakai tanpa membuat page table sendiri. x2APIC
  mengekspos ID, EOI, dan LVT timer sebagai MSR sehingga tidak perlu MMIO.
- **Keyboard di-polling, bukan IRQ1.** Alasannya sama: IRQ1 butuh IOAPIC.
  Konsekuensinya tidak ada key-release asinkron; untuk shell itu cukup.
- **Frekuensi timer dikalibrasi sendiri** saat boot (200 ms terhadap TSC),
  karena clock LAPIC berbeda-beda antar CPU. Uptime sendiri dari TSC.

## Batasan (jujur)

- Belum ada userspace, syscall, filesystem, jaringan, atau SMP. Semua berjalan
  di ring 0 tanpa isolasi.
- Belum ada paging buatan sendiri; memakai page table dari bootloader. Karena
  itu MMIO (IOAPIC, LAPIC xAPIC, GPU) belum bisa disentuh.
- Hanya x86-64, hanya boot lewat Limine.
- Tidak ada penyimpanan persisten: setiap reboot kembali bersih.
- Tidak bisa menjalankan aplikasi Windows/Linux. Untuk "PC 2 GB yang bisa
  dipakai kerja", pakai Windows 10 IoT LTSC atau distro Linux ringan; lihat
  `../README.md`.

## Rencana lanjutan

1. Page table sendiri (`x86_64::structures::paging`) → bisa memetakan MMIO,
   lalu IOAPIC dan IRQ keyboard.
2. Alokator frame fisik + `alloc` untuk pemetaan dinamis.
3. Userspace minimal (ring 3, `syscall`, ELF loader).
4. Driver penyimpanan (ATA/AHCI) + filesystem sederhana.
5. Dukungan serial input sebagai konsol utama untuk server headless.
