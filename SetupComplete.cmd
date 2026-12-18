@echo off
REM ============================================================
REM  SetupComplete.cmd - dijalankan Windows Setup sebagai SYSTEM
REM  tepat setelah instalasi selesai, sebelum login pertama.
REM
REM  Letakkan file ini (dan kedua .ps1) di:
REM      <ISO>\sources\$OEM$\$$\Setup\Scripts\
REM  atau lewat NTLite: Post-Setup (sebelum logon, sebagai SYSTEM).
REM ============================================================

setlocal
set "SRC=%~dp0"
set "DST=C:\Win11Lite"
set "LOG=%DST%\setup.log"

if not exist "%DST%" mkdir "%DST%" >nul 2>&1
echo [%DATE% %TIME%] SetupComplete mulai >> "%LOG%"

copy /Y "%SRC%01-Debloat-Win11.ps1" "%DST%\" >nul 2>&1
copy /Y "%SRC%02-Optimize-2GB.ps1" "%DST%\" >nul 2>&1

if not exist "%DST%\01-Debloat-Win11.ps1" (
    echo [%DATE% %TIME%] GAGAL: skrip tidak ditemukan di %SRC% >> "%LOG%"
    exit /b 0
)

echo [%DATE% %TIME%] jalankan 01-Debloat >> "%LOG%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%DST%\01-Debloat-Win11.ps1" -Force -RemoveOneDrive >> "%LOG%" 2>&1

echo [%DATE% %TIME%] jalankan 02-Optimize >> "%LOG%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%DST%\02-Optimize-2GB.ps1" -Force >> "%LOG%" 2>&1

echo [%DATE% %TIME%] selesai >> "%LOG%"

REM Setup butuh exit code 0, kalau tidak instalasi dianggap gagal.
exit /b 0
