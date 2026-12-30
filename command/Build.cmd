@echo off
rem Builds every file for this system into the build folder.
call "%~dp0..\tools\run.cmd" project.py build %*
