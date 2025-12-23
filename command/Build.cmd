@echo off
rem Builds the files for Windows, Linux and macOS into the build folder; prepares the computer if needed.
call "%~dp0..\tools\windows.cmd" build %*
