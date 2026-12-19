# Rust OS Remix — Linux 2 GB, kernel Rust, dan toolkit Win11 lite

Satu repo, tiga hal berbeda. Pilih sesuai kebutuhan:

| Yang Anda butuhkan | Folder | Ukuran | Status |
|---|---|---|---|
| Linux siap pakai di 2 GB RAM, tampilan ala Zorin OS | [`ubuntu-remix/`](ubuntu-remix/README.md) | ISO 1,2 GB | **rilis siap unduh** |
| OS sendiri: kernel Rust dari nol | [`rust-os/`](rust-os/README.md) | ISO 848 KB | jalan, sangat terbatas |
| Windows 11 yang diringankan | root repo | skrip | untuk mesin Win11 yang sudah ada |

## Unduh dan coba

Rilis **[remix-v1.2.0](https://github.com/antonocik/rust-os-2gb/releases/tag/remix-v1.2.0)**:
Ubuntu 24.04 LTS, **64-bit (x86_64/amd64)**, XFCE bergaya Zorin OS, bisa dipasang
permanen ke disk.

```bash
curl -LO https://github.com/antonocik/rust-os-2gb/releases/download/remix-v1.2.0/rust-os-remix-1.2-amd64-ubuntu2404.iso
curl -LO https://github.com/antonocik/rust-os-2gb/releases/download/remix-v1.2.0/rust-os-remix-1.2-amd64-ubuntu2404.iso.sha256
sha256sum -c rust-os-remix-1.2-amd64-ubuntu2404.iso.sha256

sudo dd if=rust-os-remix-1.2-amd64-ubuntu2404.iso of=/dev/sdX bs=4M status=progress conv=fsync
```

Hasil uji di QEMU 2 GB (emulasi penuh, tanpa KVM): idle 390–400 MiB dari 1,9 GiB,
boot live 60–90 detik, pemasangan ke disk ~4 menit, setelah dipasang ~2,2 GB ext4
+ swapfile 2 GB. Kernel `6.8.0-155-generic`. Detail dan batasan:
[`ubuntu-remix/README.md`](ubuntu-remix/README.md).

---

## 1. `ubuntu-remix/` — Linux yang dipakai sehari-hari

Ubuntu 24.04 (noble) dirakit ulang: debootstrap, paket dipangkas, XFCE ditata
seperti Zorin OS (panel bawah, wallpaper gradien, tema Arc-Dark, ikon Papirus),
autologin, tanpa akun online. Semua aplikasi Linux bisa dipasang lewat `apt`.

Pemasang ke disk ada dua bentuk: ikon **Pasang Rust OS** di panel (zenity), atau

```bash
sudo rustos-install --auto /dev/vda --user demo --password demo --hostname rustos-pc
```

Yang sudah diuji: pasang ke `/dev/vda` (BIOS), boot dari `/dev/vda2` (ext4),
swap 2 GB aktif, berkas buatan pengguna bertahan setelah reboot.

Build sendiri:

```bash
cd ubuntu-remix
sudo ./build.sh      # ISO di /workspace/build-ubuntu/rust-os-remix.iso
```

## 2. `rust-os/` — kernel Rust dari nol

Kernel x86-64 `no_std` tanpa dependensi eksternal, boot lewat Limine. Isinya:
konsol framebuffer + serial, memory map + heap, GDT/TSS, IDT dengan handler page
fault, timer LAPIC, uptime TSC, keyboard PS/2, dan shell interaktif.

```bash
cd rust-os
./scripts/fetch-limine.sh          # sekali saja
./scripts/build-iso.sh --bios-only # ISO ~848 KB
./scripts/run-qemu.sh
```

Ini **bukan** Windows dan **bukan** Linux: tidak ada aplikasi, tidak ada
filesystem, tidak ada jaringan. Pengaturan tampilan bertahan setelah reboot
lewat satu sektor disk ATA. Nilainya untuk belajar dan demo — ISO 848 KB,
boot di 512 MB RAM. Detail: [`rust-os/README.md`](rust-os/README.md).

## 3. Toolkit Windows 11 lite (isi asli repo ini)

File jawaban setup (`autounattend.xml`), skrip debloat/optimasi, dan panduan build
untuk membuat instalasi Windows 11 yang seringan mungkin. **Repo ini tidak berisi
ISO Windows** — Anda memakainya bersama ISO resmi milik sendiri.

### Apa yang realistis di 2 GB

| Kondisi | RAM idle | Pengalaman |
|---|---|---|
| Windows 11 24H2 fresh install | 2,5–3,5 GB | tidak bisa, swap terus |
| Windows 11 24H2 setelah toolkit ini | 1,1–1,6 GB | jalan, tugas ringan OK |
| Windows 11 IoT Enterprise LTSC 2024 + toolkit ini | 0,9–1,3 GB | paling ringan untuk Win11 |
| Windows 10 IoT LTSC 2021 | 0,7–1,0 GB | jauh lebih nyaman |

- **Bisa dipakai** untuk: Office ringan, PDF, browsing 1–2 tab, remote desktop,
  kasir/POS, digital signage.
- **Tidak nyaman** untuk: 5+ tab browser, video call, game, editing foto/video, IDE.
- Browser adalah pembunuh utama. Pakai Edge dengan Sleeping Tabs, atau Firefox
  yang di-tuning lewat `about:config`.
- **Batas hardware:** Windows 11 tidak punya versi 32-bit; setup menolak RAM
  < 4 GB (toolkit mem-bypass *penolakan installer*, bukan kebutuhan RAM-nya);
  **SSD wajib**, pagefile minimal 3 GB di SSD itu.
- Kalau tujuan Anda "PC tua 2 GB terasa normal", jawaban jujurnya: Windows 10 IoT
  LTSC 2021, atau Linux — yaitu `ubuntu-remix/` di atas.

### Cara pakai (tanpa build ISO)

```powershell
# PowerShell sebagai Administrator
Set-ExecutionPolicy -Scope Process Bypass -Force
cd <folder-repo-ini>\scripts
.\01-Debloat-Win11.ps1 -DryRun     # lihat rencananya dulu
.\01-Debloat-Win11.ps1             # 44 paket bloatware + Copilot/Recall/telemetry
.\02-Optimize-2GB.ps1 -DryRun
.\02-Optimize-2GB.ps1              # 30 service, VBS/HVCI, pagefile, Compact OS
# restart
```

Semua perubahan service bisa dibalik dengan `.\02-Optimize-2GB.ps1 -Revert`.
Untuk ISO yang bersih sejak instalasi pertama, ikuti `docs/build-guide.md`.

### Peringatan

- Pakai ISO resmi Microsoft dan lisensi sah. Repo ini tidak menyediakan atau
  memodifikasi lisensi, dan tidak membundel binary Microsoft.
- `autounattend.xml` mematikan cek TPM/Secure Boot — itu **menurunkan** keamanan.
  Jangan pakai di mesin yang menangani data sensitif.
- Skrip **tidak** mematikan Microsoft Defender. Mematikannya menghemat ~150–250 MB,
  tetapi itu trade-off keamanan yang saya serahkan ke Anda.
- Buat restore point dulu:

```powershell
Enable-ComputerRestore -Drive "C:\"
Checkpoint-Computer -Description "Sebelum Win11-Lite" -RestorePointType MODIFY_SETTINGS
```

### Ukur hasilnya

```powershell
Get-CimInstance Win32_OperatingSystem | Select-Object @{n='RAM Total GB';e={[math]::Round($_.TotalVisibleMemorySize/1MB,2)}}, @{n='RAM Bebas GB';e={[math]::Round($_.FreePhysicalMemory/1MB,2)}}
Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 10 Name, @{n='MB';e={[math]::Round($_.WorkingSet64/1MB,0)}}
Get-Service | Where-Object Status -eq 'Running' | Measure-Object
```

Target sehat di 2 GB: **RAM bebas > 700 MB setelah boot** dan **< 60 service running**.

---

## Struktur repo

```
README.md                     # halaman ini
AGENTS.md                     # catatan untuk agen/kontributor
autounattend.xml              # jawaban Setup Win11: bypass cek hardware, skip OOBE
SetupComplete.cmd             # menjalankan skrip otomatis di akhir instalasi
scripts/01-Debloat-Win11.ps1  # hapus 44 appx + Copilot/Widgets/Recall + telemetry
scripts/02-Optimize-2GB.ps1   # 30 service, VBS/HVCI off, pagefile, Compact OS (+ -Revert)
tests/Test-Scripts.ps1        # uji logika skrip lintas platform (butuh pwsh 7)
docs/build-guide.md           # 3 cara build ISO Win11 lite
rust-os/                      # kernel Rust + ISO 848 KB
ubuntu-remix/                 # ISO Ubuntu 24.04 XFCE ala Zorin (1,2 GB)
```

## Uji

```bash
# logika skrip Windows (lintas platform, butuh pwsh 7)
DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1 pwsh -NoProfile -File tests/Test-Scripts.ps1

# kernel Rust: boot headless, exit != 0 kalau ada pemeriksaan gagal
cd rust-os && ./scripts/boot-test.sh 2G max
```

## Lisensi dan batasan

- Tidak ada binary Microsoft di repo ini; tidak ada lisensi Windows yang dibundel
  atau dimodifikasi.
- `rust-os/` adalah kernel eksperimental: jangan dipakai untuk data penting.
- `ubuntu-remix/` adalah Ubuntu dengan tampilan diubah — bukan Zorin OS. Untuk
  Zorin asli: <https://zorin.com/os/>.
