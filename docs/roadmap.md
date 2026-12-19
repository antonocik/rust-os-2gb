# Peta jalan: dari kernel demo ke OS yang bisa dipakai

Dokumen ini menjawab satu pertanyaan: **apa yang dibutuhkan supaya `rust-os/`
bisa dipakai sehari-hari seperti Ubuntu terbaru, dan seberapa jauh jaraknya.**

Tulis tanggal saat membaca: semua angka di sini benar per 19 Desember 2026 dan
akan bergeser.

## Kondisi hari ini

| Aspek | Keadaan |
|---|---|
| Kernel | 3.696 baris Rust `no_std`, ISO 848 KB |
| Prosesor | ring 0 saja, tanpa isolasi, tanpa page table sendiri |
| Memori | heap 16 MiB dari memory map, tanpa paging buatan sendiri |
| Penyimpanan | 1 sektor pengaturan di disk ATA (baca/tulis), tanpa filesystem |
| Input | keyboard + mouse PS/2 di-polling, tanpa IRQ |
| Grafis | framebuffer + backbuffer, desktop digambar dari dalam kernel |
| Program | tidak ada. Shell dan desktop adalah kode kernel |
| Jaringan | tidak ada |

Perbandingan kasar: Linux 6.x sekitar 30 juta baris; Redox OS (OS Rust yang
sudah jalan 10 tahun, puluhan kontributor) sekitar 500 ribu baris dan belum
sepenuhnya bisa menggantikan Ubuntu. Jadi "seperti Ubuntu" bukan target satu
sesi, dan siapa pun yang menjanjikannya sedang menjual sesuatu.

## Dua rute

### Rute A — kernel sendiri (ini yang selama ini dikerjakan)

Semua ditulis Rust, termasuk userspace. Jujur, bisa dipakai terbatas (teks,
jendela, berkas) dalam hitungan bulan kerja fokus; bisa menggantikan Ubuntu
harian dalam hitungan tahun dan banyak kontributor.

### Rute B — kernel Linux + userland Rust

Pakai kernel Linux (driver, jaringan, filesystem sudah ada), lalu bangun
distro dengan userland Rust: init, shell, aplikasi, installer. Ini rute
`ubuntu-remix/` yang sudah ada, dinaikkan kelasnya.

Bisa dipakai harian dalam hitungan minggu. Tapi ini bukan "OS buatan sendiri";
kernelnya tetap Linux.

### Rekomendasi

Kerjakan keduanya dengan sasaran berbeda, jangan dicampur dalam satu rilis:

- **Rute A** untuk nilai proyeknya (OS sendiri, bahasa Rust) — mulai dari M1.
- **Rute B** kalau yang dibutuhkan adalah "Linux ringan bergaya Ubuntu dengan
  userland Rust" yang bisa dipakai besok.

## Rute A — tonggak

Setiap tonggak punya kriteria terima yang bisa diuji lewat `boot-test`/skrip
baru, bukan "kelihatannya jalan".

### M1. Page table sendiri + MMIO

Ganti page table bootloader dengan milik sendiri (higher-half + HHDM), lalu
petakan MMIO LAPIC/IOAPIC.

- Terima: `info` melaporkan page table sendiri dan IOAPIC aktif; keyboard,
  mouse, dan timer memakai IRQ (bukan polling); `boot-test.sh` tetap 9/9.
- Ini membuka: IRQ, driver nyata, memori per-proses.
- Sudah ada: `paging.rs` membaca CR3/PML4, membangun PML4 sendiri (`paging
  build`), dan memasangnya (`paging switch`). Terbukti di QEMU: MMIO IOAPIC
  page fault sebelum ganti tabel, lalu terbaca (versi 0x20) sesudahnya.
- Berikutnya: pasang tabel ini otomatis saat boot, program redirection table
  IOAPIC, lalu pindahkan keyboard/mouse/timer dari polling ke IRQ.
- Perkiraan: 1–2 minggu.

### M2. Ring 3 + syscall + ELF

GDT user code/data, TSS, `syscall`/`int 0x80`, ELF loader statis, satu proses.

- Terima: program user (Rust, target `x86_64-unknown-none`, di-link di
  0x400000) mencetak lewat syscall `write`; page fault di ring 3 mematikan
  proses, bukan kernel.
- Perkiraan: 2–4 minggu.

### M3. Proses dan penjadwal

Memori per-proses, `fork`/`exec`/`wait` minimal, penjadwal preemptif, `kill`.

- Terima: dua proses user berjalan bergantian; satu proses `crash` tidak
  menjatuhkan sistem; `ps` menampilkan keduanya.
- Perkiraan: 3–6 minggu.

### M4. VFS + filesystem on-disk

Blok cache, VFS, satu filesystem nyata (ext2 baca-tulis, atau format sendiri
yang sederhana), plus `mount` di disk ATA yang sudah ada.

- Terima: `ls`, `cat`, `cp`, `rm` bekerja di image disk; berkas bertahan
  setelah reboot; `persist-test.sh` diperluas untuk berkas, bukan hanya
  pengaturan.
- Perkiraan: 3–6 minggu.

### M5. Userland inti di Rust

`init`, shell, dan utilitas dasar sebagai program user; crate `libc` mini;
build userland masuk `build-iso.sh`.

- Terima: shell berjalan di ring 3; kernel tidak lagi berisi logika shell.
- Perkiraan: 4–8 minggu.

### M6. GUI di userland

Compositor + toolkit di Rust; desktop keluar dari kernel, memakai shared
memory + event dari kernel.

- Terima: jendela, tema, dan input ditangani proses user; kernel hanya
  menyediakan framebuffer dan event.
- Perkiraan: 2–4 bulan.

### M7. Driver, jaringan, paket

PCI enumeration, virtio-net, TCP/IP (mis. `smoltcp`), lalu manajer paket
sederhana yang mengambil arsip dari repo sendiri.

- Terima: `ping`/HTTP GET dari userland; `pkg install` memasang satu paket.
- Perkiraan: 2–4 bulan.

### M8. Distro

Installer ke disk, manajemen pengguna, sesi login, pembaruan.

- Terima: instalasi dari ISO ke disk kosong, lalu boot tanpa CD.
- Perkiraan: 1–2 bulan setelah M4–M7 stabil.

## Rute B — tonggak

### B1. `ubuntu-remix` ke Ubuntu terbaru

Naikkan basis dari 24.04 ke rilis LTS terbaru, perbaiki skrip bila nama paket
berubah. Terima: ISO baru boot di 2 GB dan pemasangan end-to-end lulus.

### B2. Tool default ditulis Rust

Ganti alat harian dengan padanan Rust (`rg`, `fd`, `bat`, `zellij`, `starship`),
lalu installer dan panel settings sebagai aplikasi Rust.

### B3. Sesi dan init Rust

Init/session manager Rust menggantikan bagian skrip; autostart dan tema
dikelola satu layanan Rust.

## Keputusan yang masih terbuka

1. **Rute A, Rute B, atau keduanya?** Rekomendasi: keduanya, dengan rilis
   terpisah.
2. **Untuk Rute A: M1 dulu (paging) atau M2 dulu (ring 3)?** Rekomendasi: M1,
   karena syscall butuh page table sendiri untuk memisahkan memori user dan
   kernel.
3. **Filesystem: ext2 atau format sendiri?** Rekomendasi: ext2 baca-tulis —
   bisa diinspeksi dari Linux, jadi debugging tidak butuh alat baru.

Jawaban atas tiga pertanyaan ini dicatat sebagai ADR di `docs/adr/`.
