@echo off
rem Opens PiStreamTerminal; the first start builds it. Console version: add --cli.
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0.."

set "NAME=PiStreamTerminal"
if "%~1"=="" goto find_ready
if /i "%~1"=="--cli" goto use_cli
echo Usage: Start.cmd [--cli]   without options opens the window
goto failed

:use_cli
set "NAME=pistream-cli"

:find_ready
set "PROGRAM=%CD%\build\windows-x64\%NAME%.exe"
if not exist "%PROGRAM%" goto check_tools
rem A ready build is used only while it is newer than the sources.
powershell.exe -NoProfile -Command "$built=(Get-Item -LiteralPath $env:PROGRAM).LastWriteTime; $newer=Get-ChildItem -Path app\src,app\build.rs,app\Cargo.toml,app\Cargo.lock,app\assets -Recurse -File | Where-Object { $_.LastWriteTime -gt $built }; if ($newer) { exit 1 }"
if not errorlevel 1 goto open

:check_tools
if not defined MSYS2_ROOT set "MSYS2_ROOT=C:\msys64"
set "PATH=%USERPROFILE%\.cargo\bin;%MSYS2_ROOT%\mingw64\bin;%MSYS2_ROOT%\usr\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 goto no_rust
for %%T in (gcc make m4 diff windres) do (
    where %%T >nul 2>nul
    if errorlevel 1 goto no_compiler
)

rem GMP cannot be compiled inside a path with spaces, so such a project builds in the user cache.
if defined CARGO_TARGET_DIR goto build
set "CARGO_TARGET_DIR=%CD%\app\target"
if "%CARGO_TARGET_DIR: =%"=="%CARGO_TARGET_DIR%" goto build
set "CARGO_TARGET_DIR=%LOCALAPPDATA%\PiStreamTerminal\target"
if "%CARGO_TARGET_DIR: =%"=="%CARGO_TARGET_DIR%" goto build
goto spaces

:build
set "TARGET=x86_64-pc-windows-gnu"
echo Preparing %NAME%. The first build takes several minutes, later starts are quick.
where rustup >nul 2>nul
if errorlevel 1 goto compile
rem GMP builds only when Rust itself is the GNU version, not the usual MSVC one.
if not defined RUSTUP_TOOLCHAIN set "RUSTUP_TOOLCHAIN=stable-%TARGET%"
rustup toolchain install %RUSTUP_TOOLCHAIN% --profile minimal --no-self-update
if errorlevel 1 goto build_failed

:compile
cargo build --manifest-path app\Cargo.toml --release --locked --target %TARGET% --bin %NAME%
if errorlevel 1 goto build_failed
set "PROGRAM=%CARGO_TARGET_DIR%\%TARGET%\release\%NAME%.exe"

:open
if /i "%NAME%"=="pistream-cli" goto console
start "" "%PROGRAM%"
if errorlevel 1 goto failed
exit /b 0

:console
rem The results are saved into the build folder.
if not exist build mkdir build
cd /d build
"%PROGRAM%"
set "RESULT=%ERRORLEVEL%"
pause
exit /b %RESULT%

:no_rust
echo Rust is not installed. Get it from https://rustup.rs and open this file again.
goto failed

:no_compiler
echo The C tools for GMP are missing. Install MSYS2 from https://www.msys2.org,
echo open "MSYS2 MINGW64" and run:
echo   pacman -S --needed diffutils m4 make mingw-w64-x86_64-gcc
goto failed

:spaces
echo GMP cannot be built in a path with spaces. Move the project to a folder like C:\PiStream.
goto failed

:build_failed
echo The build failed. The reason is above.

:failed
pause
exit /b 1
