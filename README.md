# Win11-Lite-2GB

Toolkit untuk membuat instalasi Windows 11 yang **seringan mungkin** dan masih bisa dipakai di mesin **2 GB RAM**.

Repo ini **bukan** file ISO. Isinya: file jawaban setup (`autounattend.xml`), skrip debloat & optimasi, dan panduan build. Anda memakainya bersama ISO Windows 11 resmi milik Anda sendiri.

---

## 1. Baca ini dulu: apa yang realistis di 2 GB

| Kondisi | RAM terpakai saat idle | Pengalaman |
|---|---|---|
| Windows 11 24H2 fresh install | 2,5–3,5 GB | tidak bisa, swap terus |
| Windows 11 24H2 setelah toolkit ini | 1,1–1,6 GB | jalan, tugas ringan OK |
| Windows 11 IoT Enterprise LTSC 2024 + toolkit ini | 0,9–1,3 GB | paling ringan untuk Win11 |
| Windows 10 IoT LTSC 2021 | 0,7–1,0 GB | jauh lebih nyaman |

Artinya:

- **Bisa boot dan dipakai** untuk: Office ringan, PDF, browsing 1–2 tab, remote desktop, kasir/POS, digital signage.
- **Tidak nyaman** untuk: Chrome 5+ tab, video call, game, editing foto/video, IDE.
- Browser adalah pembunuh utama. Di 2 GB, pakai **Microsoft Edge dengan Sleeping Tabs aktif** atau browser ringan. Firefox dengan `about:config` tuning juga bisa.

**Batas hardware yang tidak bisa dilawan software:**

- Windows 11 **tidak ada versi 32-bit**. Semua instalasi x64, jadi baseline RAM lebih tinggi.
- Setup resmi menolak RAM < 4 GB. Toolkit ini mem-bypass cek itu (`BypassRAMCheck`), tapi yang di-bypass hanya *penolakan installer* — bukan kebutuhan RAM-nya.
- **SSD wajib.** Di HDD, 2 GB RAM akan thrash dan terasa seperti hang.
- **Pagefile wajib di SSD**, minimal 3 GB. Skrip optimasi mengaturnya.

**Kalau tujuan Anda "PC tua 2 GB jadi terpakai normal", rekomendasi jujur saya:**

1. **Windows 10 IoT Enterprise LTSC 2021** — masih dapat update keamanan, jauh lebih ringan, dan driver 2 GB-class lebih lengkap. Toolkit ini tetap kompatibel.
2. **Linux Mint XFCE / Q4OS / antiX** — idle 300–500 MB. Di 2 GB hasilnya benar-benar normal, bukan sekadar "bertahan".
3. Windows 11 hanya kalau Anda **wajib** Win11 (misal tuntutan aplikasi atau kebijakan).

---

## 2. Isi repo

```
autounattend.xml              # bypass cek TPM/SecureBoot/RAM/CPU/Storage + skip OOBE + matikan BitLocker otomatis
SetupComplete.cmd             # menjalankan kedua skrip otomatis di akhir instalasi
scripts/01-Debloat-Win11.ps1  # hapus 44 paket bloatware + Copilot/Widgets/Recall + telemetry
scripts/02-Optimize-2GB.ps1   # 30 service, VBS/HVCI off, pagefile, Compact OS, visual effects (+ -Revert)
tests/Test-Scripts.ps1        # uji logika skrip lintas platform (butuh pwsh 7)
docs/build-guide.md           # 3 cara build: NTLite, tiny11 builder, install-lalu-optimasi
```

Uji logika tanpa Windows:

```bash
pwsh -File tests/Test-Scripts.ps1
```


---

## 3. Cara tercepat (tanpa build ISO)

Kalau Windows 11 sudah terinstal dan Anda hanya ingin membuatnya ringan:

```powershell
# jalankan PowerShell sebagai Administrator
Set-ExecutionPolicy -Scope Process Bypass -Force
cd <folder-repo-ini>\scripts
.\01-Debloat-Win11.ps1 -DryRun     # lihat dulu apa yang akan dihapus
.\01-Debloat-Win11.ps1
.\02-Optimize-2GB.ps1 -DryRun
.\02-Optimize-2GB.ps1
# restart
```

Untuk build ISO yang sudah bersih sejak instalasi pertama, ikuti `docs/build-guide.md`.

---

## 4. Peringatan

- Pakai **ISO resmi** dari Microsoft (atau volume licensing Anda) dan **lisensi sah**. Repo ini tidak menyediakan, tidak memodifikasi lisensi, dan tidak membundel binary Microsoft.
- `autounattend.xml` mematikan cek TPM/Secure Boot. Itu **menurunkan** postur keamanan mesin. Pahami risikonya; jangan pakai di mesin kerja yang menangani data sensitif.
- Skrip optimasi **tidak** mematikan Microsoft Defender. Menonaktifkan antivirus di mesin 2 GB memang menghemat ~150–250 MB, tapi itu trade-off keamanan yang saya serahkan ke Anda — jangan lakukan pada mesin yang terhubung internet tanpa pengawasan.
- Selalu buat **restore point** sebelum menjalankan skrip di mesin yang sudah berisi data:

```powershell
Enable-ComputerRestore -Drive "C:\"
Checkpoint-Computer -Description "Sebelum Win11-Lite" -RestorePointType MODIFY_SETTINGS
```

- Semua perubahan service bisa dibalik: `.\02-Optimize-2GB.ps1 -Revert`.

---

## 5. Kalau yang Anda mau benar-benar ringan: OS Rust sendiri

Windows 11 tidak bisa dibuat "2 GB friendly" secara ajaib — idle-nya saja
2,5–3,5 GB. Kalau tujuannya "OS kecil yang jalan normal di RAM 2 GB", folder
`rust-os/` berisi jawaban lain: kernel x86-64 yang ditulis dari nol dengan Rust,
boot lewat Limine, ISO **828 KB** (BIOS) atau 4,3 MB (BIOS+UEFI), dan sudah
diuji boot di 512 MB maupun 2 GB.

```bash
cd rust-os
./scripts/fetch-limine.sh
./scripts/build-iso.sh --bios-only
./scripts/run-qemu.sh
```

Isinya: konsol framebuffer + serial, memory map + heap, GDT/TSS, IDT dengan
handler page fault, timer LAPIC, uptime TSC, keyboard PS/2, dan shell interaktif.
Ini OS terpisah — **bukan** Windows dan tidak bisa menjalankan aplikasi Windows.
Detail lengkap, batasan, dan roadmap ada di [`rust-os/README.md`](rust-os/README.md).

### Kalau yang Anda mau adalah Linux: `ubuntu-remix/`

Versi kedua memakai **mesin Ubuntu 24.04** (bukan kernel sendiri) dengan tampilan
ala Zorin OS: panel bawah, menu aplikasi, wallpaper gradien, tema Arc-Dark.
ISO live 1,2 GB, idle ~400 MB di 2 GB RAM, dan bisa memasang aplikasi lewat `apt`.

```bash
cd ubuntu-remix
sudo ./build.sh            # ISO di /workspace/build-ubuntu/rust-os-remix.iso
```

Detail: [`ubuntu-remix/README.md`](ubuntu-remix/README.md).

---

## 6. Setelah instalasi: ukur hasilnya

```powershell
Get-CimInstance Win32_OperatingSystem | Select-Object @{n='RAM Total GB';e={[math]::Round($_.TotalVisibleMemorySize/1MB,2)}}, @{n='RAM Bebas GB';e={[math]::Round($_.FreePhysicalMemory/1MB,2)}}
Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 10 Name, @{n='MB';e={[math]::Round($_.WorkingSet64/1MB,0)}}
Get-Service | Where-Object Status -eq 'Running' | Measure-Object
```

Target sehat di 2 GB: **RAM bebas > 700 MB setelah boot**, dan **< 60 service running**.
