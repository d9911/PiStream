# Prepares Windows for a command and runs it: windows.ps1 build
# Missing tools are found, or installed with winget after one question. The PATH of Windows
# and the usual version of Rust stay as they are. Works in Windows PowerShell 5.1 and later.
param(
    [Parameter(Mandatory)]
    [ValidateSet('start', 'console', 'setup', 'build', 'check', 'download', 'release')]
    [string]$Action,
    [Parameter(ValueFromRemainingArguments)][string[]]$Rest = @()
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$app = Join-Path $root 'app'
$target = 'x86_64-pc-windows-gnu'
# GMP builds only when Rust itself is the GNU version, not the usual MSVC one.
$toolchain = "stable-$target"
# NASM is for the network library in the program for 32-bit Windows.
$packages = 'diffutils', 'm4', 'make', 'mingw-w64-x86_64-gcc', 'mingw-w64-x86_64-nasm'
$needs = @{
    start    = 'Rust', 'C tools'
    console  = 'Rust', 'C tools'
    setup    = 'Python', 'Rust', 'C tools', 'Inno Setup'
    build    = 'Python', 'Rust', 'C tools', 'Inno Setup'
    check    = 'Python', 'Rust', 'C tools'
    download = 'Python', 'GitHub CLI'
    release  = , 'Python'
}
$winget = @{
    'Python'     = 'Python.Python.3.13'
    'Rust'       = 'Rustlang.Rustup'
    'C tools'    = 'MSYS2.MSYS2'
    'Inno Setup' = 'JRSoftware.InnoSetup'
    'GitHub CLI' = 'GitHub.cli'
}

# Runs a program quietly and returns its output, or nothing if it failed.
function Read-Program([string]$Program, [string[]]$Arguments) {
    # Windows PowerShell 5.1 takes any line in stderr for an error of the script.
    $ErrorActionPreference = 'Continue'
    try { $output = & $Program @Arguments 2>$null } catch { return }
    if ($LASTEXITCODE -eq 0) { $output }
}

function Invoke-Program([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "$(Split-Path -Leaf $Program) failed with code $LASTEXITCODE" }
}

# A program that was just installed is in the registry, but not yet in this window.
function Update-Path {
    $known = $env:PATH -split ';'
    foreach ($scope in 'Machine', 'User') {
        foreach ($folder in ([Environment]::GetEnvironmentVariable('Path', $scope) -split ';')) {
            if ($folder -and $known -notcontains $folder) { $env:PATH += ";$folder"; $known += $folder }
        }
    }
    $cargo = Join-Path $env:USERPROFILE '.cargo\bin'
    if ($known -notcontains $cargo) { $env:PATH = "$cargo;$env:PATH" }
}

function Find-Python {
    $candidates = @($env:PISTREAM_PYTHON)
    $candidates += @(Read-Program 'py' @('-3', '-c', 'import sys; print(sys.executable)'))
    $candidates += @(Get-Command python.exe, python3.exe -All -ErrorAction SilentlyContinue | ForEach-Object Source)
    # Python from uv and from the installer does not have to be in PATH.
    $folders = @(
        $env:UV_PYTHON_INSTALL_DIR
        "$env:APPDATA\uv\python"
        "$env:LOCALAPPDATA\Programs\Python"
        "$env:LOCALAPPDATA\Python"
        $env:ProgramFiles
    )
    foreach ($folder in $folders) {
        if (-not $folder -or -not (Test-Path -LiteralPath $folder)) { continue }
        $candidates += @(Get-ChildItem -LiteralPath $folder -Directory -ErrorAction SilentlyContinue |
            Where-Object Name -Match '^(cpython-|pythoncore-|Python)3?' | Sort-Object Name -Descending |
            ForEach-Object { Join-Path $_.FullName 'python.exe' })
    }
    foreach ($candidate in $candidates) {
        # The files in WindowsApps only open the Store.
        if (-not $candidate -or $candidate -like '*\WindowsApps\*' -or -not (Test-Path -LiteralPath $candidate)) { continue }
        # Python from MSYS2 cannot build Windows programs; it is not made with MSC.
        # No double quotes: Windows PowerShell 5.1 loses them on the way to a program.
        $probe = "import sys, tomllib; print('MSC' in sys.version and sys.maxsize > 2**32)"
        if ((Read-Program $candidate @('-I', '-c', $probe)) -eq 'True') { return $candidate }
    }
}

function Find-Msys {
    $places = @($env:MSYS2_ROOT, "$env:SystemDrive\msys64", "$env:LOCALAPPDATA\msys64", "$env:ProgramFiles\msys64")
    foreach ($key in 'HKCU:', 'HKLM:') {
        $places += @(Get-ItemProperty "$key\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
            Where-Object { $_.PSObject.Properties['DisplayName'] -and $_.DisplayName -like 'MSYS2*' } |
            ForEach-Object { $_.PSObject.Properties['InstallLocation'].Value })
    }
    $places | Where-Object { $_ -and (Test-Path -LiteralPath "$_\usr\bin\pacman.exe") } | Select-Object -First 1
}

function Find-Inno {
    $places = @($env:ISCC)
    $places += @(Get-Command ISCC.exe -ErrorAction SilentlyContinue | ForEach-Object Source)
    foreach ($folder in ${env:ProgramFiles(x86)}, $env:ProgramFiles, "$env:LOCALAPPDATA\Programs") {
        if ($folder) { $places += "$folder\Inno Setup 7\ISCC.exe", "$folder\Inno Setup 6\ISCC.exe" }
    }
    $places | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
}

function Find-Tool([string]$Name) {
    switch ($Name) {
        'Python' { Find-Python }
        'Rust' { Get-Command rustup.exe -ErrorAction SilentlyContinue | ForEach-Object Source }
        'C tools' { Find-Msys }
        'Inno Setup' { Find-Inno }
        'GitHub CLI' { Get-Command gh.exe -ErrorAction SilentlyContinue | ForEach-Object Source }
    }
}

function Confirm-Step([string]$Question) {
    if ($env:CI) { return $true }
    return (Read-Host "$Question [Y/n]") -match '^\s*(y|yes|)\s*$'
}

function Install-Missing([string[]]$Names) {
    $commands = $Names | ForEach-Object { "winget install --exact --id $($winget[$_])" }
    Write-Host "`nMissing: $($Names -join ', ')"
    if (-not (Get-Command winget.exe -ErrorAction SilentlyContinue)) {
        throw "winget is missing too. Get 'App Installer' from the Microsoft Store, or install by hand: $($Names -join ', ')"
    }
    Write-Host "Commands:`n  $($commands -join "`n  ")"
    if (-not (Confirm-Step 'Install them now and accept their licenses?')) { throw 'Install the tools above and try again.' }
    foreach ($name in $Names) {
        Invoke-Program 'winget' @('install', '--exact', '--id', $winget[$name], '--source', 'winget',
            '--accept-package-agreements', '--accept-source-agreements')
    }
    Update-Path
}

function Initialize-Rust {
    $needed = [version]([regex]::Match([IO.File]::ReadAllText("$app\Cargo.toml"), '(?m)^rust-version = "([\d.]+)"').Groups[1].Value)
    $current = [regex]::Match("$(Read-Program 'rustup' @('run', $toolchain, 'rustc', '--version'))", '\d+\.\d+\.\d+').Value
    if (-not $current -or [version]$current -lt $needed) {
        Write-Host "Rust for GMP: $(if ($current) { "$current is older than $needed, updating" } else { 'installing' })"
        Invoke-Program 'rustup' @('toolchain', 'install', $toolchain, '--profile', 'minimal',
            '--component', 'rustfmt,clippy', '--no-self-update')
    }
    $env:RUSTUP_TOOLCHAIN = $toolchain
    if ($Action -eq 'check') { Invoke-Program 'rustup' @('component', 'add', 'rustfmt', 'clippy') }
}

function Initialize-Msys([string]$Folder) {
    $missing = $packages | Where-Object { -not (Read-Program "$Folder\usr\bin\pacman.exe" @('-Q', $_)) }
    if ($missing) {
        Write-Host "Adding to MSYS2: $($missing -join ', ')"
        Invoke-Program "$Folder\usr\bin\bash.exe" @('-lc', "pacman -Sy --needed --noconfirm $($missing -join ' ')")
    }
    $env:PATH = "$Folder\mingw64\bin;$Folder\usr\bin;$env:PATH"
}

function Initialize-Tools {
    $names = $needs[$Action]
    $missing = @($names | Where-Object { -not (Find-Tool $_) })
    if ($missing) { Install-Missing $missing }
    # Python is remembered before MSYS2 enters PATH with a Python of its own.
    $found = @{}
    foreach ($name in $names) {
        $found[$name] = Find-Tool $name
        if (-not $found[$name]) { throw "$name is installed, but not found. Open a new window and try again." }
        Write-Host ("  {0,-11} {1}" -f $name, $found[$name])
    }
    if ($found['Rust']) { Initialize-Rust }
    if ($found['C tools']) { Initialize-Msys $found['C tools'] }
    if ($found['Inno Setup']) { $env:ISCC = $found['Inno Setup'] }
    return $found['Python']
}

# A ready build is used only while it is newer than the sources.
function Test-Fresh([string]$Program) {
    if (-not (Test-Path -LiteralPath $Program)) { return $false }
    $built = (Get-Item -LiteralPath $Program).LastWriteTime
    $sources = 'src', 'assets', 'build.rs', 'Cargo.toml', 'Cargo.lock' | ForEach-Object { Join-Path $app $_ }
    -not (Get-ChildItem -LiteralPath $sources -Recurse -File | Where-Object LastWriteTime -GT $built)
}

function Start-Application([string]$Name) {
    $program = Join-Path $root "build\windows-x64\$Name.exe"
    if (-not (Test-Fresh $program)) {
        Initialize-Tools | Out-Null
        if (-not $env:CARGO_TARGET_DIR) {
            # GMP cannot be compiled inside a path with spaces.
            $folder = Join-Path $app 'target'
            if ($folder -match ' ') { $folder = Join-Path $env:LOCALAPPDATA 'PiStreamTerminal\target' }
            if ($folder -match ' ') { throw 'GMP cannot be built in a path with spaces. Move the project to a folder like C:\PiStream.' }
            $env:CARGO_TARGET_DIR = $folder
        }
        Write-Host "Preparing $Name. The first build takes several minutes, later starts are quick."
        Invoke-Program 'cargo' @('build', '--manifest-path', "$app\Cargo.toml", '--release', '--locked', '--target', $target, '--bin', $Name)
        $program = "$env:CARGO_TARGET_DIR\$target\release\$Name.exe"
    }
    if ($Name -eq 'PiStreamTerminal') { Start-Process -FilePath $program; return }
    # The console version saves its results into the current folder.
    New-Item -ItemType Directory -Force (Join-Path $root 'build') | Out-Null
    Push-Location (Join-Path $root 'build')
    try { & $program } finally { Pop-Location }
}

try {
    $env:PYTHONUTF8 = '1'
    # Messages of MSYS2 in English; in other languages this window shows them as broken letters.
    $env:LC_ALL = 'C'
    $env:LANGUAGE = 'en'
    Update-Path
    if ($Action -eq 'start') { Start-Application 'PiStreamTerminal'; exit 0 }
    if ($Action -eq 'console') { Start-Application 'pistream-cli'; exit $LASTEXITCODE }
    Write-Host 'Tools:'
    $python = Initialize-Tools
    $command = @{
        setup    = 'project.py', 'doctor'
        build    = 'project.py', 'all'
        check    = 'project.py', 'check'
        download = , 'github_files.py'
        release  = 'release.py', 'bump'
    }[$Action]
    $arguments = @(Join-Path $PSScriptRoot $command[0]) + @($command | Select-Object -Skip 1) + $Rest
    & $python @arguments
    exit $LASTEXITCODE
} catch {
    Write-Host "`nERROR: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
