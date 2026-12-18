# AGENTS.md

Repo: toolkit untuk membuat Windows 11 seringan mungkin di mesin 2 GB RAM.
Bukan distribusi ISO — tidak ada binary Microsoft di sini.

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
```

Skrip hanya berjalan penuh di Windows; di Linux tidak ada `Get-CimInstance`, `Get-AppxPackage`, atau provider registry. Karena itu setiap fungsi baru harus bisa diuji dengan stub.

## Aturan

- Target kompatibilitas: **Windows PowerShell 5.1** (bawaan Windows 11). Jangan pakai sintaks khusus PS7 (`??`, `-Parallel`, ternary).
- Jangan menyentuh `wuauserv`, `WinDefend`, `SecurityHealthService`, `mpssvc`. Optimasi boleh agresif, keamanan dasar tidak.
- Setiap aksi destruktif harus lewat `Invoke-Action` supaya `-DryRun` benar-benar tidak mengubah apa pun.
- Setiap tweak service/sistem harus punya pasangan `-Revert` di `$serviceTuning.Default` atau blok `if ($Revert)`.
- Tweak per-user ditulis lewat `Set-RegValueForUsers` (HKCU + hive profil `Default`), karena `SetupComplete.cmd` berjalan sebagai SYSTEM.
- Dokumentasi dan komentar dalam bahasa Indonesia; komentar hanya untuk hal yang tidak jelas dari kode.
