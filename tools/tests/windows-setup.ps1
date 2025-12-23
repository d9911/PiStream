# Installs the program silently, computes 1000 digits with it, updates and removes it.
param([Parameter(Mandatory)][string]$Folder, [string]$Processor = 'x86_64')
$ErrorActionPreference = 'Stop'
$setup = Get-Item (Join-Path $Folder "*-windows-$Processor-setup.exe")
$place = Join-Path ([IO.Path]::GetTempPath()) 'PiStreamTerminal-test'
$work = New-Item -ItemType Directory -Force (Join-Path ([IO.Path]::GetTempPath()) 'pistream-smoke')

function Install-Program([string[]]$Options) {
    $install = Start-Process $setup.FullName -Wait -PassThru -ArgumentList (@('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') + $Options)
    if ($install.ExitCode -ne 0) { throw "The installer failed: $($install.ExitCode)" }
}

Install-Program "/DIR=$place"
# Nobody read the terms during a silent installation, so nobody accepted them.
if (Test-Path "$env:LOCALAPPDATA\PiStreamTerminal\accepted-terms") { throw 'The terms were accepted without a question' }
foreach ($name in 'PiStreamTerminal.exe', 'pistream-cli.exe', 'LICENSE') {
    if (-not (Test-Path (Join-Path $place $name))) { throw "$name is not installed" }
}

Push-Location $work
try {
    "6`n1000`ny`nn`n" | & (Join-Path $place 'pistream-cli.exe') | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "The console version failed: $LASTEXITCODE" }
    $known = '^0:0:1000:14159265358979323846264338327950288419716939937510'
    if (-not (Select-String -Path 'pi_stream_1000_digits.txt' -Pattern $known -Quiet)) { throw 'The digits are wrong' }
} finally {
    Pop-Location
}

# The program updates itself this way: the old copy is found and replaced, then opened again.
$program = Join-Path $place 'PiStreamTerminal.exe'
Set-Content $program 'old version'
Install-Program '/UPDATE=yes'
if ((Get-Item $program).Length -lt 1MB) { throw 'The update did not replace the program' }
Start-Sleep -Seconds 3
$opened = Get-Process PiStreamTerminal -ErrorAction SilentlyContinue
Write-Output "Opened after the update: $([bool]$opened)"
if ($opened) { $opened | Stop-Process -Force; Start-Sleep -Seconds 1 }

$remove = Start-Process (Join-Path $place 'unins000.exe') -Wait -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
if ($remove.ExitCode -ne 0) { throw "Removal failed: $($remove.ExitCode)" }
# The uninstaller finishes in a copy of itself a moment later.
foreach ($attempt in 1..20) {
    if (-not (Test-Path (Join-Path $place 'PiStreamTerminal.exe'))) { break }
    Start-Sleep -Milliseconds 500
}
if (Test-Path (Join-Path $place 'PiStreamTerminal.exe')) { throw 'The program is still installed' }
Write-Output 'OK: installed, computed 1000 digits, updated, removed.'
