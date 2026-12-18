# Panduan Build — Windows 11 di 2 GB RAM

Tiga cara, dari paling praktis sampai paling manual. Pilih satu.

| Metode | Butuh | Hasil | Kesulitan |
|---|---|---|---|
| A. NTLite | PC Windows + ISO resmi | ISO bersih, bloatware tidak pernah terpasang | sedang |
| B. tiny11 builder | PC Windows + ADK + review script | ISO sangat kecil | tinggi |
| C. Install normal + skrip | PC Windows + ISO resmi | instalasi bersih setelah 1x reboot | mudah |

Metode A adalah rekomendasi default.

---

## 0. Prasyarat

1. **ISO Windows 11 resmi** dari Microsoft (halaman *Download Windows 11 Disk Image*) atau dari volume licensing Anda. Verifikasi hash-nya:
   ```powershell
   Get-FileHash .\Win11_24H2_x64.iso -Algorithm SHA256
   ```
2. **PC Windows 10/11** untuk membangun image. NTLite tidak jalan di Linux/macOS.
3. **USB 8 GB** (16 GB kalau ingin menyertakan driver).
4. **Driver offline mesin target** — chipset, storage (Intel RST/VMD, AMD RAID), LAN, WiFi, audio. Tanpa driver storage, Setup tidak akan melihat disk sama sekali. Unduh dari situs vendor sebelum mulai.
5. **Lisensi Windows 11 yang sah.** Toolkit ini tidak menyentuh aktivasi.

---

## 1. Pilih edisi — ini menentukan segalanya di 2 GB

| Edisi | Idle RAM (setelah toolkit) | Catatan |
|---|---|---|
| Windows 11 IoT Enterprise LTSC 2024 | ~0,9–1,3 GB | **paling ringan**, tanpa Store/Copilot/Widgets, support 10 tahun |
| Windows 11 23H2 Home/Pro | ~1,2–1,6 GB | lebih ringan dari 24H2 |
| Windows 11 24H2 Home/Pro | ~1,4–1,8 GB | paling berat; butuh CPU dengan POPCNT/SSE4.2 |
| Windows 10 IoT Enterprise LTSC 2021 | ~0,7–1,0 GB | **pilihan terbaik** kalau tidak wajib Win11 |

LTSC hanya tersedia lewat volume licensing / MSDN, bukan unduhan publik. Kalau tidak punya aksesnya, gunakan 23H2 lalu jalankan toolkit ini.

**Hindari** Windows 11 Home S mode dan edisi dengan Device Encryption aktif.

---

## 2. Metode A — NTLite

### 2.1 Siapkan sumber

1. Extract ISO ke folder, misalnya `D:\ISO\Win11`.
2. Pastikan ada `D:\ISO\Win11\sources\install.wim` (atau `install.esd` — konversi dulu):
   ```powershell
   dism /Export-Image /SourceImageFile:D:\ISO\Win11\sources\install.esd /SourceIndex:1 /DestinationImageFile:D:\ISO\Win11\sources\install.wim /Compress:max
   ```
3. Jalankan NTLite → **Add → Image directory** → pilih `D:\ISO\Win11`. Pilih edisi yang ingin diedit (satu per satu).

### 2.2 Components — yang aman dihapus

Hapus (aman, hemat RAM + disk):

- **Windows Apps**: semua yang ada di daftar `01-Debloat-Win11.ps1` (Xbox, Bing, Teams, Clipchamp, Feedback Hub, Maps, People, Skype, Solitaire, Office Hub, Get Help, Tips, Mixed Reality, Your Phone, Zune, Copilot/AI components).
- **System Apps**: *Content Delivery Manager* (kalau ada), *Windows Copilot*, *Widgets / News and Interests*.
- **Multimedia**: Media Center legacy, sample media, *Windows Media Player legacy* (hati-hati kalau butuh codec).
- **System**: *Fax*, *Work Folders*, *Windows Insider Hub*, *Disk Cleanup* (opsional), *Windows Defender Application Guard*.
- **Network**: *SMB 1.0*, *Telnet Client*, *TFTP Client*.
- **Language**: bahasa selain yang dipakai + *Handwriting recognition* + *Math Recognizer*.

**Jangan dihapus** (sering bikin masalah di mesin kecil yang butuh stabilitas):

- *Windows Update*, *Servicing Stack*, *Windows Defender*, *Security Center*
- *WinSxS* dan *Component Store* (NTLite akan menolak; jangan dipaksa)
- *Windows Search* (kalau Anda masih ingin pencarian file cepat)
- *Print Spooler* (kalau ada printer)
- *WinRE / Recovery* — kalau dihapus Anda kehilangan opsi repair
- *WebView2 / Edge* — banyak installer aplikasi modern butuh ini
- *Hyper-V / VBS* — hapus lewat skrip `-Revert` saja kalau perlu dikembalikan

### 2.3 Post-Setup

Di tab **Post-Setup**, tambahkan:

1. `SetupComplete.cmd` → **Before logon**, **as SYSTEM**.
2. Copy `01-Debloat-Win11.ps1`, `02-Optimize-2GB.ps1`, dan `SetupComplete.cmd` ke folder yang sama (`$OEM$\$$\Setup\Scripts\` kalau menaruhnya manual di ISO).

### 2.4 Apply

1. Tab **Apply** → **Create ISO** (atau langsung **Create USB**).
2. Tulis ISO ke USB dengan Rufus: **GPT / UEFI (non-CSRM)**, FAT32 atau NTFS.
3. Salin `autounattend.xml` ke **root** USB.

Struktur USB yang benar:

```
USB:\
├── autounattend.xml
├── boot\
├── efi\
├── sources\
│   └── $OEM$\$$\Setup\Scripts\   <- SetupComplete.cmd + 2 file .ps1
└── setup.exe
```

### 2.5 Integrasi driver (kalau Setup tidak melihat disk)

NTLite → **Integrate → Drivers** → tambahkan folder driver storage/chipset → Apply.
Alternatif cepat: matikan **Intel VMD / RAID** di BIOS dan set SATA ke **AHCI**.

---

## 3. Metode B — tiny11 builder (pihak ketiga)

Proyek `ntdevlabs/tiny11builder` adalah skrip PowerShell yang memangkas ISO secara agresif.

Kalau memakainya:

1. Jalankan **di VM**, bukan di PC kerja Anda.
2. **Baca seluruh skrip** sebelum eksekusi. Skrip ini mengunduh komponen dan memodifikasi `install.wim` dengan hak administrator penuh.
3. Butuh Windows ADK (komponen *Deployment Tools*).
4. Skrip ini menonaktifkan banyak hal sekaligus, termasuk hal yang Anda mungkin butuhkan (Store, WinRE, Defender di beberapa versi). Setelah jadi, jalankan `02-Optimize-2GB.ps1` untuk tuning tambahan.

Repo ini tidak membundel atau menjalankan skrip tersebut — review sendiri sebelum dipakai.

---

## 4. Metode C — install normal lalu optimasi (paling aman)

1. Buat USB dengan **Rufus**. Rufus punya opsi centang:
   - *Remove requirement for 4 GB RAM + Secure Boot + TPM 2.0*
   - *Remove requirement for an online Microsoft account*
2. Install Windows seperti biasa, buat akun **lokal** (bukan akun Microsoft — akun MS memicu sinkronisasi + OneDrive).
3. Login, lalu jalankan:
   ```powershell
   Set-ExecutionPolicy -Scope Process Bypass -Force
   cd C:\Win11Lite\scripts
   .\01-Debloat-Win11.ps1 -DryRun     # review dulu
   .\01-Debloat-Win11.ps1 -RemoveOneDrive
   .\02-Optimize-2GB.ps1
   ```
4. Restart. Ukur dengan perintah di bagian 6.

Kelemahan metode ini: komponen Windows yang dihapus lewat NTLite (misalnya language pack, komponen multimedia) tidak ikut terbuang, jadi ukuran disk lebih besar. Untuk RAM, hasilnya hampir sama.

---

## 5. Instalasi full-unattended (opsional)

`autounattend.xml` di repo ini sengaja berhenti di layar pemilihan disk, supaya tidak menghapus data. Kalau Anda yakin akan menghapus seluruh disk, tambahkan blok berikut di dalam `<component name="Microsoft-Windows-Setup">` (pass `windowsPE`), sebelum `<UserData>`:

```xml
<DiskConfiguration>
  <Disk wcm:action="add">
    <DiskID>0</DiskID>
    <WillWipeDisk>true</WillWipeDisk>
    <CreatePartitions>
      <CreatePartition wcm:action="add">
        <Order>1</Order><Type>EFI</Type><Size>300</Size>
      </CreatePartition>
      <CreatePartition wcm:action="add">
        <Order>2</Order><Type>MSR</Type><Size>16</Size>
      </CreatePartition>
      <CreatePartition wcm:action="add">
        <Order>3</Order><Type>Primary</Type><Extend>true</Extend>
      </CreatePartition>
    </CreatePartitions>
    <ModifyPartitions>
      <ModifyPartition wcm:action="add">
        <Order>1</Order><PartitionID>1</PartitionID><Format>FAT32</Format><Label>System</Label>
      </ModifyPartition>
      <ModifyPartition wcm:action="add">
        <Order>2</Order><PartitionID>3</PartitionID><Format>NTFS</Format><Label>Windows</Label><Letter>C</Letter>
      </ModifyPartition>
    </ModifyPartitions>
  </Disk>
  <WillShowUI>OnError</WillShowUI>
</DiskConfiguration>

<ImageInstall>
  <OSImage>
    <InstallTo>
      <DiskID>0</DiskID><PartitionID>3</PartitionID>
    </InstallTo>
    <InstallFrom>
      <MetaData wcm:action="add">
        <Key>/IMAGE/INDEX</Key><Value>6</Value>
      </MetaData>
    </InstallFrom>
  </OSImage>
</ImageInstall>
```

- `<Value>6</Value>` adalah index edisi di `install.wim`. Cek dengan `dism /Get-WimInfo /WimFile:...`.
- Untuk memilih edisi tertentu tanpa index, tambahkan kunci produk generik di `<UserData>`:
  ```xml
  <ProductKey>
    <Key>VK7JG-NPHTM-C97JM-9MPGT-3V66T</Key>  <!-- Pro, hanya untuk pemilihan edisi -->
    <WillShowUI>OnError</WillShowUI>
  </ProductKey>
  ```

---

## 6. Checklist setelah instalasi

- [ ] Install driver chipset + storage + GPU + audio. **Jangan** pakai driver pack "all-in-one" dari sumber tidak jelas.
- [ ] Aktifkan Windows dengan lisensi Anda.
- [ ] Jalankan Windows Update **sekali** sampai bersih, lalu biarkan (jangan dimatikan).
- [ ] Pastikan pagefile ada: `Get-CimInstance Win32_PageFileSetting`
- [ ] Pastikan Compact OS aktif: `compact /compactos:query`
- [ ] Matikan aplikasi startup yang tidak perlu: Task Manager → Startup apps
- [ ] Browser: Edge → Settings → *Sleeping tabs* aktif, *Startup boost* mati. Maksimal 2–3 tab di 2 GB.
- [ ] Kalau ada SSD kecil: matikan `System Restore` untuk drive selain C:, dan set `Storage Sense` aktif.

Ukur hasil:

```powershell
Get-CimInstance Win32_OperatingSystem |
  Select-Object @{n='RAM Total GB';e={[math]::Round($_.TotalVisibleMemorySize/1MB,2)}},
                @{n='RAM Bebas GB';e={[math]::Round($_.FreePhysicalMemory/1MB,2)}}

Get-Process | Sort-Object WorkingSet64 -Descending |
  Select-Object -First 10 Name, @{n='MB';e={[math]::Round($_.WorkingSet64/1MB,0)}}

(Get-Service | Where-Object Status -eq 'Running').Count
```

Target: RAM bebas > 700 MB, service berjalan < 60.

---

## 7. Troubleshooting

| Gejala | Penyebab | Solusi |
|---|---|---|
| "This PC can't run Windows 11" | `autounattend.xml` tidak terbaca | Harus di **root** USB, nama tepat `autounattend.xml`, bukan `.txt`. Bisa juga tambahkan `LabConfig` manual di `regedit` saat Setup (Shift+F10) |
| "No drives were found" | driver storage / VMD aktif | Matikan Intel VMD / set AHCI di BIOS, atau inject driver di NTLite |
| Setup restart loop | `SetupComplete.cmd` return code ≠ 0 | Pastikan `exit /b 0` di akhir; cek `C:\Win11Lite\setup.log` |
| "Windows could not complete the installation" | OOBE butuh akun online | Pastikan `HideOnlineAccountScreens=true`; atau Shift+F10 → `OOBE\BYPASSNRO` |
| Appx masih ada setelah login | removal gagal di fase SYSTEM | Jalankan ulang `01-Debloat-Win11.ps1` sebagai admin setelah login |
| Pencarian file lambat / tidak menemukan apa pun | `WSearch` dimatikan | `Set-Service WSearch -StartupType Automatic; Start-Service WSearch` |
| Printer tidak terdeteksi | `Spooler` di-set Manual | `Set-Service Spooler -StartupType Automatic; Start-Service Spooler` |
| WSL2 / Docker / Hyper-V / emulator tidak jalan | VBS + hypervisor dimatikan | `.\02-Optimize-2GB.ps1 -Revert` lalu restart |
| Sistem terasa lebih lambat setelah Compact OS | CPU sangat lemah, dekompresi membebani | `compact /compactos:never` |
| BSOD / aplikasi crash setelah debloat | komponen yang dihapus masih dibutuhkan | Restore point, atau install ulang tanpa `-Aggressive` |
| Update gagal terus | versi dipin (`TargetReleaseVersion`) | Hapus nilai `TargetReleaseVersion` di `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate` |

Semua tweak service dan sistem bisa dibalik:

```powershell
.\02-Optimize-2GB.ps1 -Revert
```

---

## 8. Batasan yang perlu Anda terima

- **2 GB adalah batas bawah, bukan target.** Windows 11 x64 tidak punya varian 32-bit. Kernel + sesi dasar saja sudah ~600–800 MB sebelum aplikasi apa pun.
- **Swap akan sering terjadi.** Pagefile di SSD membuatnya tidak terasa seperti hang, tapi tetap lambat. Di HDD, jangan harap banyak.
- **Memori terkompresi tetap dipakai.** Jangan matikan *memory compression* — di 2 GB itu justru membantu.
- **Menonaktifkan VBS/HVCI dan Defender menurunkan keamanan.** Skrip ini hanya mematikan VBS; Defender tetap aktif. Kalau Anda mematikan Defender juga (~150–250 MB), pahami risikonya dan jangan lakukan pada mesin berisi data sensitif.
- **Bypass cek TPM/Secure Boot bukan sihir.** Mesin tetap tidak akan mendapat semua fitur keamanan Windows 11, dan update besar tertentu bisa menolak terpasang.
