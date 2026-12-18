<#
.SYNOPSIS
    Optimasi Windows 11 untuk mesin 2 GB RAM.

.DESCRIPTION
    Bagian 2 dari toolkit Win11-Lite-2GB. Fokus: membebaskan RAM dan
    mengurangi I/O background.

    Perubahan besar yang dilakukan:
      - Service non-esensial -> Disabled/Manual
      - VBS + HVCI (Memory Integrity) dimatikan  (~150-400 MB)
      - Pagefile dipatok di SSD                 (wajib untuk 2 GB)
      - Compact OS                              (hemat ~2-4 GB disk)
      - Hibernasi dimatikan                     (hemat disk + matikan Fast Startup)
      - Efek visual -> "best performance"
      - Windows Update dipin ke versi sekarang  (update keamanan tetap jalan)

    Defender dan Windows Update TIDAK dimatikan.

.PARAMETER Revert
    Kembalikan service, pagefile, VBS, dan efek visual ke default Windows.

.PARAMETER DryRun
    Tampilkan rencana tanpa mengeksekusi.

.PARAMETER KeepSearchIndex
    Jangan matikan layanan Windows Search (indexing). Di 2 GB layanan ini
    sering memakan 80-150 MB, tapi tanpa indexing pencarian file lambat.

.PARAMETER NoCompactOs
    Lewati Compact OS. Berguna kalau CPU sangat lemah (dibawah dual-core).

.PARAMETER HighPerformance
    Set power plan ke High Performance (konsumsi daya naik, khusus desktop).

.EXAMPLE
    .\02-Optimize-2GB.ps1 -DryRun
    .\02-Optimize-2GB.ps1 -KeepSearchIndex
    .\02-Optimize-2GB.ps1 -Revert
#>
#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding()]
param(
    [switch]$Revert,
    [switch]$DryRun,
    [switch]$Force,
    [switch]$KeepSearchIndex,
    [switch]$NoCompactOs,
    [switch]$HighPerformance,
    [int]$PageFileInitialMB = 2048,
    [int]$PageFileMaxMB = 4096,
    [string]$LogDirectory = "$env:SystemDrive\Win11Lite\logs"
)

$ErrorActionPreference = 'Continue'
$script:Warnings = 0

function Write-Log {
    param([string]$Message, [ValidateSet('INFO', 'OK', 'WARN', 'SKIP')][string]$Level = 'INFO')
    $line = "[{0}] {1,-4} {2}" -f (Get-Date -Format 'HH:mm:ss'), $Level, $Message
    switch ($Level) {
        'OK'   { Write-Host $line -ForegroundColor Green }
        'WARN' { Write-Host $line -ForegroundColor Yellow; $script:Warnings++ }
        'SKIP' { Write-Host $line -ForegroundColor DarkGray }
        default { Write-Host $line }
    }
}

function Invoke-Action {
    param([string]$Description, [scriptblock]$Action)
    if ($DryRun) { Write-Log "DRY-RUN  $Description" 'SKIP'; return }
    try {
        & $Action | Out-Null
        Write-Log $Description 'OK'
    }
    catch {
        Write-Log "$Description -> $($_.Exception.Message)" 'WARN'
    }
}

function ConvertTo-ProviderPath {
    param([string]$Path)
    if ($Path -match '^(HKLM|HKCU|HKU|HKCR|HKCC):') { return $Path }
    return ($Path -replace '^(HKLM|HKCU|HKU|HKCR|HKCC)', '${1}:')
}

function Set-RegValue {
    param([string]$Path, [string]$Name, $Value, [string]$Type = 'DWord')
    Invoke-Action "registry $Path\$Name = $Value" {
        $p = ConvertTo-ProviderPath $Path
        if (-not (Test-Path $p)) { New-Item -Path $p -Force | Out-Null }
        New-ItemProperty -Path $p -Name $Name -Value $Value -PropertyType $Type -Force | Out-Null
    }
}

function Set-RegValueForUsers {
    param([string]$Path, [string]$Name, $Value, [string]$Type = 'DWord')
    Set-RegValue -Path $Path -Name $Name -Value $Value -Type $Type
    if ($DryRun) { return }

    $defaultHive = Join-Path $env:SystemDrive 'Users\Default\NTUSER.DAT'
    if (-not (Test-Path $defaultHive)) { return }

    $mounted = $false
    try {
        & reg.exe load 'HKU\W11LiteDefault' $defaultHive 2>$null | Out-Null
        $mounted = ($LASTEXITCODE -eq 0)
        if (-not $mounted) { return }
        $target = ConvertTo-ProviderPath ($Path -replace '^HKCU', 'HKU\W11LiteDefault')
        if (-not (Test-Path $target)) { New-Item -Path $target -Force | Out-Null }
        New-ItemProperty -Path $target -Name $Name -Value $Value -PropertyType $Type -Force | Out-Null
    }
    catch {
        Write-Log "profil Default tidak bisa ditulis ($Name): $($_.Exception.Message)" 'SKIP'
    }
    finally {
        if ($mounted) {
            for ($i = 0; $i -lt 3; $i++) {
                [gc]::Collect(); [gc]::WaitForPendingFinalizers()
                & reg.exe unload 'HKU\W11LiteDefault' 2>$null | Out-Null
                if ($LASTEXITCODE -eq 0) { break }
                Start-Sleep -Milliseconds 400
            }
        }
    }
}

# Target = nilai saat optimasi, Default = nilai asli Windows untuk -Revert.
$serviceTuning = @(
    @{ Name = 'DiagTrack';        Target = 'Disabled'; Default = 'Automatic' },
    @{ Name = 'dmwappushservice'; Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'SysMain';          Target = 'Disabled'; Default = 'Automatic' },
    @{ Name = 'WSearch';          Target = 'Disabled'; Default = 'Automatic' },
    @{ Name = 'RemoteRegistry';   Target = 'Disabled'; Default = 'Disabled' },
    @{ Name = 'RetailDemo';       Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'MapsBroker';       Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'WalletService';    Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'XblAuthManager';   Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'XblGameSave';      Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'XboxNetApiSvc';    Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'XboxGipSvc';       Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'WMPNetworkSvc';    Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'SharedAccess';     Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'lmhosts';          Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'Fax';              Target = 'Disabled'; Default = 'Manual' },
    @{ Name = 'TrkWks';           Target = 'Disabled'; Default = 'Automatic' },
    @{ Name = 'WerSvc';           Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'Spooler';          Target = 'Manual';   Default = 'Automatic' },
    @{ Name = 'PrintNotify';      Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'WbioSrvc';         Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'stisvc';           Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'TabletInputService'; Target = 'Manual'; Default = 'Manual' },
    @{ Name = 'SensrSvc';         Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'SCardSvr';         Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'PhoneSvc';         Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'DPS';              Target = 'Manual';   Default = 'Automatic' },
    @{ Name = 'WdiServiceHost';   Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'WdiSystemHost';    Target = 'Manual';   Default = 'Manual' },
    @{ Name = 'DoSvc';            Target = 'Manual';   Default = 'Automatic' }
)

# ---------------------------------------------------------------- start ------

$mode = if ($Revert) { 'REVERT' } elseif ($DryRun) { 'DRY-RUN' } else { 'EKSEKUSI' }
Write-Host ""
Write-Host "  Win11-Lite-2GB  |  02 Optimize" -ForegroundColor Cyan
Write-Host "  Mode: $mode" -ForegroundColor Cyan
Write-Host ""

if (-not $DryRun) {
    if (-not (Test-Path $LogDirectory)) { New-Item -ItemType Directory -Path $LogDirectory -Force | Out-Null }
    Start-Transcript -Path (Join-Path $LogDirectory "02-optimize-$(Get-Date -Format 'yyyyMMdd-HHmmss').log") -Force | Out-Null
}

$os = Get-CimInstance Win32_OperatingSystem
$ramGB = [math]::Round($os.TotalVisibleMemorySize / 1MB, 2)
Write-Log "OS: $($os.Caption) build $($os.BuildNumber)"
Write-Log "RAM terpasang: $ramGB GB"

if (-not $Revert -and $ramGB -gt 4) {
    Write-Log "RAM > 4 GB. Optimasi ini tetap aman, tapi beberapa tweak (misal WSearch) berlebihan." 'WARN'
}

if (-not $Force -and -not $DryRun) {
    $prompt = if ($Revert) { 'Kembalikan semua tweak ke default Windows?' } else { 'Terapkan optimasi 2 GB?' }
    Write-Host ""
    $answer = Read-Host "$prompt (y/N)"
    if ($answer -notmatch '^(y|ya|yes)$') {
        Write-Log "Dibatalkan oleh user." 'SKIP'
        Stop-Transcript | Out-Null
        return
    }
}

# --------------------------------------------------------------- services ---

Write-Log "--- services ---"
foreach ($svc in $serviceTuning) {
    if ($svc.Name -eq 'WSearch' -and $KeepSearchIndex -and -not $Revert) {
        Write-Log "WSearch dilewati (-KeepSearchIndex)" 'SKIP'
        continue
    }

    $startupType = if ($Revert) { $svc.Default } else { $svc.Target }
    $service = Get-Service -Name $svc.Name -ErrorAction SilentlyContinue
    if (-not $service) {
        Write-Log "service $($svc.Name) tidak ada" 'SKIP'
        continue
    }

    Invoke-Action "service $($svc.Name) -> $startupType" {
        if ($service.Status -eq 'Running' -and $startupType -eq 'Disabled') {
            Stop-Service -Name $svc.Name -Force -ErrorAction SilentlyContinue
        }
        if ($Revert -and $startupType -eq 'Automatic') {
            # Set-Service tidak bisa delayed-auto; sc.exe bisa.
            & sc.exe config $svc.Name 'start=' 'delayed-auto' | Out-Null
        }
        else {
            Set-Service -Name $svc.Name -StartupType $startupType -ErrorAction Stop
        }
    }
}

# ------------------------------------------------------- virtualisasi ------

Write-Log "--- VBS / Memory Integrity ---"
if ($Revert) {
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard' 'EnableVirtualizationBasedSecurity' 1
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity' 'Enabled' 1
    Invoke-Action "bcdedit hypervisorlaunchtype auto" { & bcdedit.exe /set hypervisorlaunchtype auto | Out-Null }
}
else {
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard' 'EnableVirtualizationBasedSecurity' 0
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard' 'RequirePlatformSecurityFeatures' 0
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity' 'Enabled' 0
    Invoke-Action "bcdedit hypervisorlaunchtype off" { & bcdedit.exe /set hypervisorlaunchtype off | Out-Null }
    Write-Log "VBS off mengurangi keamanan (hypervisor-based isolation). Trade-off untuk RAM 2 GB." 'WARN'
}

# --------------------------------------------------------------- pagefile ---

Write-Log "--- pagefile ---"
if ($Revert) {
    Invoke-Action "pagefile -> system managed" {
        $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction Stop
        Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $true } -ErrorAction Stop
    }
}
else {
    Invoke-Action "pagefile tetap $PageFileInitialMB-$PageFileMaxMB MB di $env:SystemDrive" {
        $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction Stop
        if ($cs.AutomaticManagedPagefile) {
            Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false } -ErrorAction Stop
        }

        $pfName = "$env:SystemDrive\pagefile.sys"
        $existing = Get-CimInstance Win32_PageFileSetting -Filter "Name='$($pfName.Replace('\', '\\'))'" -ErrorAction SilentlyContinue
        if ($existing) {
            Set-CimInstance -InputObject $existing -Property @{
                InitialSize = $PageFileInitialMB
                MaximumSize = $PageFileMaxMB
            } -ErrorAction Stop
        }
        else {
            New-CimInstance -ClassName Win32_PageFileSetting -Property @{
                Name        = $pfName
                InitialSize = $PageFileInitialMB
                MaximumSize = $PageFileMaxMB
            } -ErrorAction Stop
        }
    }
}

# ------------------------------------------------------ memori & disk ------

if (-not $Revert) {
    Write-Log "--- memori & disk ---"

    Invoke-Action "pastikan memory compression aktif" {
        $mm = Get-MMAgent -ErrorAction Stop
        if (-not $mm.MemoryCompression) { Enable-MMAgent -MemoryCompression -ErrorAction Stop }
    }

    Invoke-Action "matikan hibernasi (sekaligus Fast Startup)" { & powercfg.exe /hibernate off | Out-Null }

    Invoke-Action "matikan reserved storage" {
        & DISM.exe /Online /Set-ReservedStorageState /State:Disabled | Out-Null
    }

    if (-not $NoCompactOs) {
        Invoke-Action "Compact OS" { & compact.exe /compactos:always | Out-Null }
    }
    else {
        Write-Log "Compact OS dilewati (-NoCompactOs)" 'SKIP'
    }

    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' 'ClearPageFileAtShutdown' 0
    Set-RegValue 'HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters' 'EnableSuperfetch' 0
}
else {
    Invoke-Action "hibernasi aktif kembali" { & powercfg.exe /hibernate on | Out-Null }
}

# ------------------------------------------------------- efek visual -------

Write-Log "--- efek visual ---"
if ($Revert) {
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects' 'VisualFXSetting' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' 'EnableTransparency' 1
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'TaskbarAnimations' 1
}
else {
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects' 'VisualFXSetting' 2
    Set-RegValueForUsers 'HKCU\Control Panel\Desktop' 'UserPreferencesMask' ([byte[]](0x90, 0x12, 0x03, 0x80, 0x10, 0x00, 0x00, 0x00)) 'Binary'
    Set-RegValueForUsers 'HKCU\Control Panel\Desktop' 'DragFullWindows' '0' 'String'
    Set-RegValueForUsers 'HKCU\Control Panel\Desktop' 'MenuShowDelay' '20' 'String'
    Set-RegValueForUsers 'HKCU\Control Panel\Desktop' 'MinAnimate' '0' 'String'
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'TaskbarAnimations' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'ListviewAlphaSelect' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'ListviewShadow' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'EnableAeroPeek' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' 'EnableTransparency' 0
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize' 'StartupDelayInMSec' 0
}

# --------------------------------------------------- background & update ---

Write-Log "--- background app & Windows Update ---"
if ($Revert) {
    Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy' 'LetAppsRunInBackground' 0
    Invoke-Action "hapus pin versi Windows Update" {
        Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate' -Name 'TargetReleaseVersion', 'TargetReleaseVersionInfo' -Force -ErrorAction Stop
    }
}
else {
    Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy' 'LetAppsRunInBackground' 2
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' 'GlobalUserDisabled' 1
    Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Search' 'BackgroundAppGlobalToggle' 0

    # Pin ke versi Windows yang sekarang, supaya tidak ada upgrade fitur
    # mendadak yang menambah beban. Update keamanan tetap berjalan.
    $displayVersion = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -ErrorAction SilentlyContinue).DisplayVersion
    if ($displayVersion) {
        Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate' 'TargetReleaseVersion' 1
        Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate' 'TargetReleaseVersionInfo' $displayVersion 'String'
        Write-Log "Windows Update dipin ke versi $displayVersion"
    }

    Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization' 'DODownloadMode' 1
}

if ($HighPerformance -and -not $Revert) {
    Invoke-Action "power plan: High Performance" { & powercfg.exe /setactive SCHEME_MIN | Out-Null }
}

# -------------------------------------------------------------- laporan ----

Write-Log "--- laporan ---"
$osNow = Get-CimInstance Win32_OperatingSystem
$freeMB = [math]::Round($osNow.FreePhysicalMemory / 1KB, 0)
$runningServices = (Get-Service | Where-Object Status -eq 'Running').Count
Write-Log "RAM bebas saat ini: $freeMB MB"
Write-Log "Service berjalan: $runningServices"
Write-Log "Peringatan: $script:Warnings"

if (-not $Revert -and $freeMB -lt 500) {
    Write-Log "RAM bebas < 500 MB. Restart dulu, lalu ukur lagi. Kalau masih rendah, jalankan 01-Debloat-Win11.ps1 -Aggressive." 'WARN'
}

if (-not $DryRun) {
    Write-Log "Restart diperlukan agar service dan VBS berlaku."
    Stop-Transcript | Out-Null
}
