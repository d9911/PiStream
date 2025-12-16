# Installs the program silently, computes 1000 digits with it and removes it.
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'
$setup = Get-Item (Join-Path $Folder '*-setup.exe')
$place = Join-Path ([IO.Path]::GetTempPath()) 'PiStreamTerminal-test'
$work = New-Item -ItemType Directory -Force (Join-Path ([IO.Path]::GetTempPath()) 'pistream-smoke')

$install = Start-Process $setup.FullName -Wait -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=$place"
if ($install.ExitCode -ne 0) { throw "The installer failed: $($install.ExitCode)" }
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

$remove = Start-Process (Join-Path $place 'unins000.exe') -Wait -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
if ($remove.ExitCode -ne 0) { throw "Removal failed: $($remove.ExitCode)" }
# The uninstaller finishes in a copy of itself a moment later.
foreach ($attempt in 1..20) {
    if (-not (Test-Path (Join-Path $place 'PiStreamTerminal.exe'))) { break }
    Start-Sleep -Milliseconds 500
}
if (Test-Path (Join-Path $place 'PiStreamTerminal.exe')) { throw 'The program is still installed' }
Write-Output 'OK: installed, computed 1000 digits, removed.'
