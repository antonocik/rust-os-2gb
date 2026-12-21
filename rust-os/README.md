# Rust OS — OS kecil berbahasa Rust dengan desktop bergaya Zorin OS

![Desktop Rust OS](docs/screenshots/desktop.png)

Kernel x86-64 yang ditulis dari nol dengan Rust (`no_std`), boot lewat
[Limine](https://github.com/limine-bootloader/limine), plus desktop grafis:
panel bawah dengan jam, app grid, jendela yang bisa digeser dan ditutup, kursor
mouse, serta tema terang/gelap dengan pilihan warna aksen.

Jalan di RAM 2 GB (diuji juga di 512 MB). ISO BIOS saja 884 KB. Ada ramfs
in-memory (berkas, direktori, jendela Berkas) supaya isi RAM bisa dijelajahi
dari desktop maupun dari shell.

Ini **bukan** Windows dan **bukan** Zorin OS: tidak ada satu baris pun kode
Ubuntu/GNOME di sini. Ini kernel sendiri dengan desktop tiruan, jadi tidak bisa
menjalankan aplikasi Windows/Linux.

## Zorin OS: apa yang bisa dan tidak bisa ditiru

| Zorin OS | Rust OS |
|---|---|
| Distro Ubuntu + GNOME + Zorin Desktop | kernel sendiri (`no_std`), tanpa userspace |
| Panel bawah, app grid, tema, aksen warna | ada, digambar langsung ke framebuffer |
| Jendela, drag, fokus, tombol tutup | ada, dikelola window manager mini |
| Ribuan aplikasi (apt, Flatpak, Snap) | tidak ada aplikasi pihak ketiga |
| Files/Nautilus, editor, ribuan paket | ramfs 2 MiB + shell, jendela Berkas |
| ISO ~2,6 GB, RAM 2 GB (Core) / 512 MB (Lite) | ISO 884 KB, RAM 512 MB–2 GB |

Kalau yang dicari adalah Zorin OS asli, ambil dari <https://zorin.com/os/>.
Kalau yang dicari OS kecil yang *terlihat* seperti itu, ini dia.

## Desktop

| App grid (5 aplikasi) | Jendela Berkas (ramfs) |
|---|---|
| ![App grid](docs/screenshots/launcher.png) | ![Berkas](docs/screenshots/files.png) |

| Pengaturan tampilan | Tema terang |
|---|---|
| ![Pengaturan](docs/screenshots/settings.png) | ![Tema terang](docs/screenshots/light.png) |

| Aksen ungu + wallpaper Senja | |
|---|---|
| ![Aksen ungu](docs/screenshots/theme-purple.png) | |

- **Panel bawah**: tombol `Apps`, pintasan Terminal / Sistem / Berkas /
  Tampilan / Tentang, jam dari RTC CMOS, tanggal, dan uptime.
- **App grid**: klik `Apps` atau tekan `Esc` untuk membuka; `Esc` lagi untuk
  menutup. `F1`–`F5` langsung membuka Terminal, Sistem, Berkas, Tampilan,
  Tentang.
- **Jendela**: geser lewat title bar, klik untuk fokus, tombol `x` untuk
  menutup. Jendela yang terakhir difokus tampil di atas.
- **Pengaturan tampilan**: tema Gelap/Terang, 5 warna aksen, 3 wallpaper —
  langsung diterapkan.
- **Terminal**: shell yang sama dengan mode teks, dirender di dalam jendela.
- **Berkas**: menampilkan isi ramfs (direktori, ukuran, pemakaian), ikut
  berubah saat berkas dibuat atau dihapus dari shell.
- **Keyboard**: ketikan masuk ke jendela terminal yang aktif. Tekan `` ` ``
  untuk membuka/memfokuskan terminal.

## Angka nyata

| Artefak | Ukuran |
|---|---|
| Kernel ELF (`rust-os`) | 138 KB |
| ISO BIOS saja | **884 KB** |
| ISO BIOS + UEFI | 4,3 MB (3 MB di antaranya image El Torito UEFI bawaan Limine) |

| Uji | Hasil |
|---|---|
| RAM 2 GB | desktop + shell jalan, 21/21 pemeriksaan boot lulus |
| RAM 512 MB | desktop + shell jalan, 21/21 pemeriksaan boot lulus |
| Tanpa framebuffer (`-vga none`) | jatuh ke mode teks serial, shell tetap jalan |
| Timer | LAPIC ~100 Hz (dikalibrasi otomatis), uptime dari TSC |
| Page fault | handler melaporkan CR2/RIP/RSP lalu halt |
| Mouse & keyboard PS/2 | klik, drag, fokus, tombol tutup, ketik di terminal |
| Pengaturan | tema/aksen/wallpaper bertahan setelah reboot (disk ATA) |

## Fitur

- **Boot**: Limine (base revision 5), BIOS dan UEFI, ISO hybrid.
- **Grafis**: backbuffer 32-bit, gradien wallpaper, alpha blending, glyph 8×8
  dari `font8x8`, kursor mouse dua warna, blit cepat (memcpy per baris).
- **Desktop**: window manager mini (z-order, fokus, drag, tutup), panel, app
  grid, jam RTC, tema terang/gelap, aksen warna.
- **Memori**: ringkasan memory map, heap 16 MiB dari region *usable* terbesar
  lewat HHDM, allocator `linked_list_allocator`. Backbuffer 4 MB diambil dari
  heap yang sama.
- **CPU**: GDT + TSS, IDT, handler page fault / GPF / invalid opcode /
  double fault (IST), timer LAPIC lewat x2APIC.
- **Input**: keyboard PS/2 dan mouse PS/2 (polling), plus serial COM1.
- **Konsol**: grid karakter 80×24 yang dirender ke jendela Terminal dan
  dicerminkan ke serial 115200 8N1.
- **Penyimpanan**: pengaturan tampilan (tema, aksen, wallpaper) ditulis ke
  sektor 1 disk ATA primary master dan dibaca lagi saat boot. Tanpa disk,
  pengaturan tetap jalan di memori.
- **ramfs**: filesystem in-memory (BTreeMap di balik `Mutex`), batas 64 entri
  dan 2 MiB data, path dinormalisasi (`//`, `.`, `..`), seed dua berkas contoh.
- **Shell**: `help`, `info`, `mem`, `map`, `cpu`, `uptime`, `alloc`, `release`,
  `theme`, `accent`, `wallpaper`, `settings`, `echo`, `clear`, `ls`, `mkdir`,
  `write`, `cat`, `cp`, `rm`, `tree`, `df`, `date`, `sleep`, `rand`, `crash`,
  `reboot`, `halt`.

## Unduh

ISO siap pakai ada di halaman rilis:
<https://github.com/antonocik/rust-os-2gb/releases/tag/rust-os-v0.3.0>

| Berkas | Isi |
|---|---|
| `rust-os-0.3.0.iso` | BIOS + UEFI (4,3 MB) |
| `rust-os-0.3.0-bios.iso` | BIOS saja (896 KB) |

```bash
qemu-system-x86_64 -m 2G -cdrom rust-os-0.3.0.iso
```

## Prasyarat

```bash
# Rust nightly + target bare-metal
rustup toolchain install nightly --profile minimal --target x86_64-unknown-none

# alat build dan uji
sudo apt install qemu-system-x86 xorriso mtools build-essential curl
```

`rust-toolchain.toml` sudah mengunci channel nightly dan target, jadi `cargo`
memakai toolchain yang benar otomatis.

## Build

```bash
cd rust-os

./scripts/fetch-limine.sh            # unduh Limine 12.12.0 + build tool bios-install
./scripts/build-iso.sh               # ISO BIOS + UEFI -> build/rust-os.iso
./scripts/build-iso.sh --bios-only   # ISO BIOS saja (~848 KB)
```

## Jalankan

```bash
./scripts/run-qemu.sh                 # 2 GB RAM, jendela QEMU
MEM=512M ./scripts/run-qemu.sh        # uji di RAM lebih kecil
DISPLAY=none ./scripts/run-qemu.sh    # headless, konsol di serial
DISK=none ./scripts/run-qemu.sh       # tanpa disk, pengaturan tidak disimpan
```

`run-qemu.sh` membuat `build/disk.img` (8 MB) sekali dan memakainya lagi di
setiap jalan, jadi tema/aksen/wallpaper yang Anda pilih bertahan setelah QEMU
ditutup.

Di QEMU, klik di dalam jendela supaya mouse dan keyboard masuk ke guest.

## Uji otomatis

```bash
./scripts/boot-test.sh 2G max
./scripts/boot-test.sh 512M max
./scripts/persist-test.sh
```

`boot-test.sh` boot headless, mengirim perintah lewat serial, memeriksa 21 hal
(boot, allocator, dan seluruh perintah ramfs), lalu mengembalikan status ≠ 0
kalau ada yang gagal. `persist-test.sh` memakai image disk sementara: boot
pertama mengubah tema/aksen/wallpaper lewat shell, boot kedua memeriksa
pengaturan itu terbaca kembali. Output serial lengkap dicetak saat gagal.

## Struktur

```
Cargo.toml                 # workspace + profil rilis (LTO, opt-level=z, strip)
rust-toolchain.toml        # nightly + target x86_64-unknown-none
.cargo/config.toml         # target default
limine.conf                # entri boot
docs/screenshots/          # tangkapan layar desktop
kernel/
  build.rs                 # meneruskan linker.ld ke linker
  linker.ld                # higher-half 0xffffffff80000000 + section request
  src/main.rs              # entry point, urutan init, panic handler
  src/limine.rs            # protokol Limine: request/response, HHDM, memmap
  src/framebuffer.rs       # Display: put_pixel, fill, scroll, blit backbuffer
  src/surface.rs           # backbuffer: rect, gradien, alpha, lingkaran, teks
  src/gui.rs               # desktop: wallpaper, panel, app grid, jendela, tema
  src/mouse.rs             # PS/2 mouse (port AUX, polling) + paket 3 byte
  src/rtc.rs               # jam/tanggal CMOS
  src/console.rs           # grid karakter 80x24 + cermin ke serial
  src/serial.rs            # driver 16550 (COM1)
  src/memory.rs            # ringkasan dan tabel memory map
  src/allocator.rs         # heap dari region usable + HHDM
  src/gdt.rs               # GDT + TSS (IST double fault)
  src/interrupts.rs        # IDT, exception, timer, kalibrasi
  src/apic.rs              # x2APIC: ID, EOI, LVT timer (via MSR)
  src/timer.rs             # kalibrasi TSC + uptime
  src/keyboard.rs          # PS/2 scancode set 1 + antrian SPSC
  src/fs.rs                # ramfs in-memory: mkdir/write/read/list/remove
  src/shell.rs             # shell (dipakai desktop dan mode teks)
  src/disk.rs              # disk ATA PIO (primary master, LBA28)
  src/settings.rs          # pengaturan tampilan, disimpan di sektor 1
scripts/                   # fetch-limine, build-iso, run-qemu, boot-test
```

## Keputusan teknis yang perlu diketahui

- **Request Limine ditaruh di section sendiri** (`.limine_reqs_start`,
  `.limine_reqs`, `.limine_reqs_end`) dan diurutkan lewat linker script.
  Bootloader berhenti memindai saat menemukan *end marker*; kalau urutannya
  acak, tag base revision tidak terbaca dan protokol turun ke revisi 0.
- **Heap tidak memakai array statis besar.** Array `.bss` 16 MB membuat file
  ELF (dan ISO) ikut membengkak, jadi heap diambil dari memory map saat runtime.
- **Konsol butuh heap**, karena isinya disimpan sebagai grid sel karakter
  (`Vec<Cell>`). Urutan init di `main.rs` karena itu: heap → konsol → banner.
  Kalau heap belum siap, konsol jatuh ke mode serial saja (0×0 karakter).
- **Semua komposisi lewat backbuffer** (4 MB, `Vec<u32>`), lalu satu blit ke
  framebuffer. Tanpa ini, jendela yang digeser meninggalkan sisa dan kursor
  berkedip. Kursor digambar langsung ke framebuffer setelah blit sehingga
  otomatis terhapus pada frame berikutnya.
- **Timer memakai x2APIC, bukan PIC/PIT.** Limine mem-mask semua entri IOAPIC
  dan HHDM tidak memetakan halaman MMIO LAPIC/IOAPIC, jadi jalur klasik
  PIC → IOAPIC tidak bisa dipakai tanpa page table sendiri.
- **Keyboard dan mouse di-polling, bukan IRQ1/IRQ12.** Alasannya sama: IRQ
  butuh IOAPIC. Konsekuensinya tidak ada event asinkron; loop desktop memanggil
  `mouse::poll()` yang juga menyedot byte keyboard dari controller.
- **Mouse memakai protokol 3 byte** (flag, dx, dy) dengan sign bit di byte
  pertama; paket dengan bit overflow dibuang supaya kursor tidak melompat.
- **Serial tidak boleh memblokir kernel.** `serial::send` menunggu bit THR
  kosong hanya sampai batas iterasi, lalu membuang byte. Tanpa batas itu,
  desktop membeku di tengah boot kalau ujung chardev tidak pernah didrain
  (misalnya `-serial unix:...` tanpa pembaca).
- **Jam diambil dari RTC CMOS** (BCD, mode 12/24 jam), bukan dari uptime,
  supaya panel menampilkan waktu nyata. Kalau RTC tidak terbaca, panel jatuh
  ke jam uptime.
- **Frekuensi timer dikalibrasi sendiri** saat boot (200 ms terhadap TSC),
  karena clock LAPIC berbeda-beda antar CPU.

## Batasan (jujur)

- Belum ada userspace, syscall, filesystem persisten, jaringan, atau SMP.
  ramfs hanya hidup di RAM: 64 entri, 2 MiB, hilang saat reboot. Semua berjalan
  di ring 0 tanpa isolasi.
- Belum ada paging buatan sendiri; memakai page table dari bootloader. Karena
  itu MMIO (IOAPIC, LAPIC xAPIC, GPU) belum bisa disentuh.
- Desktop ini bukan Zorin OS: tidak ada GTK/GNOME, tidak ada aplikasi pihak
  ketiga, tidak ada multi-monitor.
- Hanya x86-64, hanya boot lewat Limine.
- Penyimpanan hanya satu sektor pengaturan. Belum ada filesystem, jadi tidak
  ada berkas atau direktori; pengaturan kembali ke bawaan kalau disk diganti
  atau sektornya ditimpa.

## Rencana lanjutan

1. Page table sendiri (`x86_64::structures::paging`) → MMIO, lalu IOAPIC dan
   IRQ keyboard/mouse.
2. Alokator frame fisik + pemetaan dinamis, supaya backbuffer tidak lagi
   bergantung pada satu region.
3. Driver penyimpanan (ATA/AHCI) + filesystem di disk → ramfs jadi persisten.
4. Userspace minimal (ring 3, `syscall`, ELF loader).
5. Aplikasi desktop tambahan: editor teks, penampil gambar, monitor sistem
   dengan grafik.
