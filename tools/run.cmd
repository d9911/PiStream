@echo off
rem Starts a script of this folder with a suitable Python: run.cmd project.py build
rem The files in command call it on Windows.
setlocal EnableExtensions DisableDelayedExpansion
set "PYTHONUTF8=1"
rem Python is found before MSYS2 enters PATH: its own Python cannot build Windows programs.
set "PYTHON="
for %%P in ("py -3" "python" "python3") do (
    if not defined PYTHON %%~P -c "import tomllib" >nul 2>nul && set "PYTHON=%%~P"
)
if not defined PYTHON (
    echo Python 3.11 or later is missing. Run: winget install Python.Python.3.13
    set "RESULT=1"
    goto finish
)
for /f "delims=" %%E in ('%PYTHON% -c "import sys; print(sys.executable)"') do set "PYTHON=%%E"
rem GMP builds only when Rust itself is the GNU version, not the usual MSVC one.
if not defined RUSTUP_TOOLCHAIN set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu"
if not defined MSYS2_ROOT set "MSYS2_ROOT=C:\msys64"
set "PATH=%USERPROFILE%\.cargo\bin;%MSYS2_ROOT%\mingw64\bin;%MSYS2_ROOT%\usr\bin;%PATH%"
"%PYTHON%" "%~dp0%~1" %2 %3 %4
set "RESULT=%ERRORLEVEL%"

:finish
if not defined CI pause
exit /b %RESULT%
