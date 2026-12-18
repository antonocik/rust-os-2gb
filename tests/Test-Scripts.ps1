<#
.SYNOPSIS
    Uji logika skrip tanpa Windows.

.DESCRIPTION
    Skrip utama hanya bisa berjalan penuh di Windows, tapi fungsi intinya
    (logging, guard DryRun, penulisan registry, penghapusan appx, tabel
    service) bisa diuji lintas platform dengan PowerShell 7:

        pwsh -File tests/Test-Scripts.ps1

    Cmdlet Windows (Get-AppxPackage, New-ItemProperty, dst) diganti stub di
    file ini, lalu fungsi asli diekstrak dari AST skrip target. Yang diuji
    adalah kode asli, bukan salinannya.
#>
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$script:failures = 0
function Assert($cond, $msg) { if ($cond) { Write-Host "PASS $msg" -ForegroundColor Green } else { Write-Host "FAIL $msg" -ForegroundColor Red; $script:failures++ } }

foreach ($file in @('scripts/01-Debloat-Win11.ps1', 'scripts/02-Optimize-2GB.ps1')) {
    $ast = [System.Management.Automation.Language.Parser]::ParseFile((Join-Path $repoRoot $file), [ref]$null, [ref]$null)
    $defs = $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] }, $true) |
        ForEach-Object { [scriptblock]::Create($_.Extent.Text) }
    foreach ($d in $defs) { . $d }

    $assignments = $ast.FindAll({
        param($n)
        $n -is [System.Management.Automation.Language.AssignmentStatementAst] -and
        $n.Left -is [System.Management.Automation.Language.VariableExpressionAst]
    }, $true) | Where-Object { $_.Extent.Text -match '^\$(serviceTuning|bloat)\s*=' }
    foreach ($a in $assignments) { . ([scriptblock]::Create($a.Extent.Text)) }
}

$script:Warnings = 0
$script:calls = [System.Collections.ArrayList]::new()
$DryRun = $false

Write-Log 'tes info'
Write-Log 'tes warn' 'WARN'
Assert ($script:Warnings -eq 1) 'Write-Log WARN menambah counter'

Invoke-Action 'sukses' { $script:calls.Add('ok') > $null }
Assert ($script:calls.Count -eq 1) 'Invoke-Action mengeksekusi action'
Invoke-Action 'gagal' { throw 'boom' }
Assert ($script:Warnings -eq 2) 'Invoke-Action menangkap exception jadi WARN'
$DryRun = $true
Invoke-Action 'dry' { $script:calls.Add('should-not-run') > $null }
Assert ($script:calls.Count -eq 1) 'Invoke-Action tidak mengeksekusi saat DryRun'

$script:regWrites = 0
function Test-Path { param($Path) $true }
function New-Item { param($Path, $ItemType, [switch]$Force) }
function New-ItemProperty { param($Path, $Name, $Value, $PropertyType, [switch]$Force) $script:regWrites++ }

Set-RegValue 'HKLM\SOFTWARE\Test' 'Foo' 1
Assert ($script:regWrites -eq 0) 'Set-RegValue no-op saat DryRun'

$DryRun = $false
Set-RegValue 'HKLM\SOFTWARE\Test' 'Foo' 1
Assert ($script:regWrites -eq 1) 'Set-RegValue menulis saat eksekusi'
Set-RegValue 'HKLM\SOFTWARE\Test' 'Bar' '24H2' 'String'
Assert ($script:regWrites -eq 2) 'Set-RegValue menerima tipe String'

$script:removed = [System.Collections.ArrayList]::new()
$script:packages = @()
function Get-AppxPackage { param($Name, [switch]$AllUsers, $ErrorAction) $script:packages }
function Get-AppxProvisionedPackage { param([switch]$Online) @() }
function Remove-AppxPackage { param($Package, [switch]$AllUsers, $ErrorAction) $script:removed.Add($Package) > $null }
function Remove-AppxProvisionedPackage { param([switch]$Online, $PackageName, $ErrorAction) }

Remove-AppxByPattern -Pattern @('Microsoft.BingNews')
Assert ($script:removed.Count -eq 0) 'appx tidak terpasang -> tidak ada remove'

$script:packages = @(
    [pscustomobject]@{ Name = 'Microsoft.BingNews'; PackageFullName = 'Microsoft.BingNews_1.0_x64__8wekyb3d8bbwe' },
    [pscustomobject]@{ Name = 'Microsoft.BingNews'; PackageFullName = 'Microsoft.BingNews_1.0_neutral__8wekyb3d8bbwe' }
)
Remove-AppxByPattern -Pattern @('Microsoft.BingNews')
Assert ($script:removed.Count -eq 2) 'semua varian arsitektur dihapus'
Assert ($script:removed[0] -eq 'Microsoft.BingNews_1.0_x64__8wekyb3d8bbwe') 'PackageFullName dipakai'

$names = $serviceTuning | ForEach-Object { $_.Name }
Assert ($names.Count -eq ($names | Select-Object -Unique).Count) 'tidak ada duplikat di serviceTuning'
Assert (($serviceTuning | Where-Object { $_.Target -notin @('Disabled', 'Manual') }).Count -eq 0) 'semua Target valid'
Assert (($serviceTuning | Where-Object { $_.Default -notin @('Automatic', 'Manual', 'Disabled') }).Count -eq 0) 'semua Default valid'
Assert (-not ($names -contains 'wuauserv')) 'Windows Update tidak disentuh'
Assert (-not ($names -contains 'WinDefend')) 'Defender tidak disentuh'
Assert (-not ($names -contains 'mpssvc')) 'Firewall tidak disentuh'
Assert ($serviceTuning.Count -ge 25) 'jumlah service yang dioptimasi wajar'
Assert (($bloat | Where-Object { $_ -notmatch '^[A-Za-z0-9.]+$' }).Count -eq 0) 'nama paket bloat valid'

Write-Host ""
Write-Host "failures = $script:failures"
if ($script:failures -gt 0) { exit 1 }
