<#
.SYNOPSIS
    Menghapus bloatware dan mematikan fitur berat Windows 11.

.DESCRIPTION
    Bagian 1 dari toolkit Win11-Lite-2GB. Fokus: mengurangi jumlah proses,
    service, dan background task yang berjalan setelah boot.

    Yang TIDAK dilakukan skrip ini: mematikan Microsoft Defender,
    menghapus Windows Update, atau memodifikasi lisensi.

.PARAMETER DryRun
    Tampilkan rencana perubahan tanpa mengeksekusi apa pun.

.PARAMETER Force
    Lewati konfirmasi dan pembuatan restore point (dipakai saat unattended).

.PARAMETER RemoveOneDrive
    Uninstall OneDrive.

.PARAMETER RemoveEdge
    Uninstall Microsoft Edge. Berisiko: banyak aplikasi memanggil WebView2/Edge.

.PARAMETER Aggressive
    Hapus juga Photos, Store, Notepad, Paint, Terminal, dan komponen tambahan.

.EXAMPLE
    .\01-Debloat-Win11.ps1 -DryRun

.EXAMPLE
    .\01-Debloat-Win11.ps1 -RemoveOneDrive
#>
#Requires -Version 5.1
#Requires -RunAsAdministrator
[CmdletBinding()]
param(
    [switch]$DryRun,
    [switch]$Force,
    [switch]$RemoveOneDrive,
    [switch]$RemoveEdge,
    [switch]$Aggressive,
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

# Menulis ke profil user aktif DAN profil Default, supaya tweak tetap berlaku
# untuk user baru. Saat dijalankan sebagai SYSTEM, HKCU bukan milik user asli.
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

function Remove-AppxByPattern {
    param([string[]]$Pattern)
    foreach ($p in $Pattern) {
        $packages = @()
        try { $packages = Get-AppxPackage -AllUsers -Name $p -ErrorAction SilentlyContinue } catch { }

        if (-not $packages -or $packages.Count -eq 0) {
            Write-Log "appx $p (tidak terpasang)" 'SKIP'
            continue
        }

        foreach ($pkg in $packages) {
            Invoke-Action "hapus appx $($pkg.Name)" {
                Remove-AppxPackage -Package $pkg.PackageFullName -AllUsers -ErrorAction Stop
            }
        }

        Invoke-Action "hapus provisi $p" {
            Get-AppxProvisionedPackage -Online |
                Where-Object { $_.DisplayName -like $p } |
                ForEach-Object { Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName -ErrorAction Stop }
        }
    }
}

# ---------------------------------------------------------------- start ------

Write-Host ""
Write-Host "  Win11-Lite-2GB  |  01 Debloat" -ForegroundColor Cyan
Write-Host "  Mode: $(if ($DryRun) { 'DRY-RUN (tidak ada perubahan)' } else { 'EKSEKUSI' })" -ForegroundColor Cyan
Write-Host ""

if (-not $DryRun) {
    if (-not (Test-Path $LogDirectory)) { New-Item -ItemType Directory -Path $LogDirectory -Force | Out-Null }
    Start-Transcript -Path (Join-Path $LogDirectory "01-debloat-$(Get-Date -Format 'yyyyMMdd-HHmmss').log") -Force | Out-Null
}

$os = Get-CimInstance Win32_OperatingSystem
Write-Log "OS: $($os.Caption) build $($os.BuildNumber)"
Write-Log "RAM terpasang: $([math]::Round($os.TotalVisibleMemorySize / 1MB, 2)) GB"

if ([int]$os.BuildNumber -lt 22000) {
    Write-Log "Build ini bukan Windows 11. Skrip tetap jalan, tapi daftar appx bisa berbeda." 'WARN'
}

if (-not $Force -and -not $DryRun) {
    Write-Host ""
    Write-Host "Skrip akan menghapus aplikasi bawaan dan mengubah kebijakan sistem." -ForegroundColor Yellow
    $answer = Read-Host "Lanjutkan? (y/N)"
    if ($answer -notmatch '^(y|ya|yes)$') {
        Write-Log "Dibatalkan oleh user." 'SKIP'
        Stop-Transcript | Out-Null
        return
    }
}

# ------------------------------------------------------------ restore point --

if (-not $DryRun -and -not $Force) {
    Invoke-Action "buat restore point" {
        Enable-ComputerRestore -Drive "$env:SystemDrive\" -ErrorAction Stop
        Checkpoint-Computer -Description 'Sebelum Win11-Lite debloat' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop
    }
}

# ---------------------------------------------------------------- bloatware --

Write-Log "--- menghapus aplikasi bawaan ---"

$bloat = @(
    'Microsoft.BingNews', 'Microsoft.BingWeather', 'Microsoft.BingFinance', 'Microsoft.BingSports',
    'Microsoft.BingSearch',
    'Microsoft.GetHelp', 'Microsoft.Getstarted', 'Microsoft.Microsoft3DViewer',
    'Microsoft.MicrosoftOfficeHub', 'Microsoft.MicrosoftSolitaireCollection',
    'Microsoft.MicrosoftStickyNotes', 'Microsoft.MixedReality.Portal', 'Microsoft.OneConnect',
    'Microsoft.People', 'Microsoft.SkypeApp', 'Microsoft.WindowsFeedbackHub', 'Microsoft.WindowsMaps',
    'Microsoft.WindowsSoundRecorder', 'Microsoft.YourPhone', 'Microsoft.ZuneMusic', 'Microsoft.ZuneVideo',
    'Clipchamp.Clipchamp', 'MicrosoftTeams', 'MSTeams', 'Microsoft.Todos', 'Microsoft.PowerAutomateDesktop',
    'Microsoft.WindowsAlarms', 'Microsoft.Wallet', 'Microsoft.MicrosoftJournal',
    'Microsoft.Xbox.TCUI', 'Microsoft.XboxApp', 'Microsoft.XboxGameOverlay', 'Microsoft.XboxGamingOverlay',
    'Microsoft.XboxIdentityProvider', 'Microsoft.XboxSpeechToTextOverlay', 'Microsoft.GamingApp',
    'Microsoft.WindowsCommunicationsApps', 'Microsoft.549981C3F5F10',
    'Microsoft.OutlookForWindows', 'Microsoft.Copilot', 'Microsoft.Windows.Ai.Copilot.Provider',
    'Microsoft.Windows.CrossDevice', 'Microsoft.StartExperiencesApp', 'Microsoft.Windows.DevHome'
)

if ($Aggressive) {
    $bloat += @(
        'Microsoft.Windows.Photos', 'Microsoft.WindowsCamera', 'Microsoft.WindowsStore',
        'Microsoft.DesktopAppInstaller', 'Microsoft.WindowsTerminal',
        'Microsoft.Paint', 'Microsoft.ScreenSketch', 'Microsoft.WindowsNotepad'
    )
    Write-Log "Mode Aggressive: Photos, Store, Notepad, Paint, Terminal ikut dihapus." 'WARN'
}

Remove-AppxByPattern -Pattern $bloat

# ------------------------------------------------------- fitur opsional -----

Write-Log "--- fitur opsional ---"
$features = @('WorkFolders-Client', 'Printing-XPSServices-Features', 'FaxService')
if ($Aggressive) { $features += @('Internet-Explorer-Optional-amd64', 'MathRecognizer') }

foreach ($feature in $features) {
    Invoke-Action "nonaktifkan fitur $feature" {
        $state = (Get-WindowsOptionalFeature -Online -FeatureName $feature -ErrorAction Stop).State
        if ($state -ne 'Disabled') {
            Disable-WindowsOptionalFeature -Online -FeatureName $feature -NoRestart -ErrorAction Stop
        }
    }
}

Invoke-Action "hapus komponen Recall" {
    $recall = Get-WindowsOptionalFeature -Online -FeatureName Recall -ErrorAction SilentlyContinue
    if ($recall -and $recall.State -ne 'Disabled') {
        Disable-WindowsOptionalFeature -Online -FeatureName Recall -NoRestart -ErrorAction Stop
    }
}

# ------------------------------------------------------------- kebijakan -----

Write-Log "--- kebijakan: iklan, telemetry, Copilot, Widgets ---"

# Aplikasi konsumen otomatis (Candy Crush dkk) tidak lagi terpasang sendiri.
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableWindowsConsumerFeatures' 1
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableSoftLanding' 1
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableWindowsSpotlightFeatures' 1
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableConsumerAccountStateContent' 1

# Telemetry minimal. Di Home/Pro Windows memaksa nilai 1; 0 hanya berlaku di Enterprise.
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection' 'AllowTelemetry' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection' 'DoNotShowFeedbackNotifications' 1

# Copilot, Widgets, Chat, Recall.
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI' 'DisableAIDataAnalysis' 1
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI' 'AllowRecallEnablement' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Dsh' 'AllowNewsAndInterests' 0
Set-RegValue 'HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Communications' 'ConfigureChatAutoInstall' 0

Set-RegValueForUsers 'HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'TaskbarMn' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'ShowCopilotButton' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'Start_IrisRecommendations' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'ShowSyncProviderNotifications' 0

# Hasil pencarian web di Start Menu: hemat proses + hilangkan iklan.
Set-RegValueForUsers 'HKCU\Software\Policies\Microsoft\Windows\Explorer' 'DisableSearchBoxSuggestions' 1
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Search' 'BingSearchEnabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\Search' 'CortanaConsent' 0

# Iklan & pelacakan.
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' 'Enabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Siuf\Rules' 'NumberOfSIUFInPeriod' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'ContentDeliveryAllowed' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'OemPreInstalledAppsEnabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'PreInstalledAppsEnabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SilentInstalledAppsEnabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-310093Enabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-338389Enabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-338393Enabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SystemPaneSuggestionsEnabled' 0
Set-RegValueForUsers 'HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'RotatingLockScreenOverlayEnabled' 0

# Activity feed / timeline memakan memori dan I/O.
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\System' 'EnableActivityFeed' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\System' 'PublishUserActivities' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\System' 'UploadUserActivities' 0

# Edge: matikan proses background yang hidup terus.
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Edge' 'BackgroundModeEnabled' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Edge' 'StartupBoostEnabled' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Edge' 'EdgeCollectionsEnabled' 0
Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Edge' 'ShowRecommendationsEnabled' 0

# ------------------------------------------------------ scheduled tasks -----

Write-Log "--- scheduled task ---"
$tasks = @(
    @{ Path = '\Microsoft\Windows\Application Experience\'; Name = 'Microsoft Compatibility Appraiser' },
    @{ Path = '\Microsoft\Windows\Application Experience\'; Name = 'ProgramDataUpdater' },
    @{ Path = '\Microsoft\Windows\Application Experience\'; Name = 'StartupAppTask' },
    @{ Path = '\Microsoft\Windows\Autochk\'; Name = 'Proxy' },
    @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'Consolidator' },
    @{ Path = '\Microsoft\Windows\Customer Experience Improvement Program\'; Name = 'UsbCeip' },
    @{ Path = '\Microsoft\Windows\DiskDiagnostic\'; Name = 'Microsoft-Windows-DiskDiagnosticDataCollector' },
    @{ Path = '\Microsoft\Windows\Feedback\Siuf\'; Name = 'DmClient' },
    @{ Path = '\Microsoft\Windows\Feedback\Siuf\'; Name = 'DmClientOnScenarioDownload' },
    @{ Path = '\Microsoft\Windows\Windows Error Reporting\'; Name = 'QueueReporting' },
    @{ Path = '\Microsoft\Windows\CloudExperienceHost\'; Name = 'CreateObjectTask' },
    @{ Path = '\Microsoft\Windows\Maintenance\'; Name = 'WinSAT' }
)

foreach ($t in $tasks) {
    Invoke-Action "disable task $($t.Path)$($t.Name)" {
        Disable-ScheduledTask -TaskPath $t.Path -TaskName $t.Name -ErrorAction Stop
    }
}

# ------------------------------------------------------------- OneDrive -----

if ($RemoveOneDrive) {
    Write-Log "--- OneDrive ---"
    Invoke-Action "uninstall OneDrive" {
        $setup = Join-Path $env:SystemRoot 'System32\OneDriveSetup.exe'
        if (-not (Test-Path $setup)) { $setup = Join-Path $env:SystemRoot 'SysWOW64\OneDriveSetup.exe' }
        if (Test-Path $setup) { Start-Process $setup -ArgumentList '/uninstall' -Wait -NoNewWindow }
    }
    Set-RegValue 'HKLM\SOFTWARE\Policies\Microsoft\Windows\OneDrive' 'DisableFileSyncNGSC' 1
}

# ----------------------------------------------------------------- Edge -----

if ($RemoveEdge) {
    Write-Log "--- Microsoft Edge ---"
    Write-Log "Menghapus Edge dapat memutus WebView2 dan aplikasi yang memakainya." 'WARN'
    Invoke-Action "uninstall Edge" {
        $edgePattern = Join-Path ${env:ProgramFiles(x86)} 'Microsoft\Edge\Application\*\Installer\setup.exe'
        $installer = Get-ChildItem -Path $edgePattern -ErrorAction Stop | Select-Object -First 1
        Start-Process $installer.FullName -ArgumentList '--uninstall', '--system-level', '--verbose-logging', '--force-uninstall' -Wait -NoNewWindow
    }
}

# --------------------------------------------------------------- ringkasan --

Write-Log "--- selesai ---"
Write-Log "Peringatan: $script:Warnings"
if (-not $DryRun) {
    Write-Log "Restart diperlukan agar perubahan berlaku."
    Stop-Transcript | Out-Null
}
