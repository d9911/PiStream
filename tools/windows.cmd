@echo off
rem Runs windows.ps1 for the files in command and keeps the window open to read the result.
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0windows.ps1" %*
set "RESULT=%ERRORLEVEL%"
if "%~1"=="start" if "%RESULT%"=="0" exit /b 0
if not defined CI pause
exit /b %RESULT%
