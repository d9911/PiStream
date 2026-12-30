@echo off
rem Waits for GitHub and puts the files of all systems into the build folder.
call "%~dp0..\tools\run.cmd" github_files.py %*
