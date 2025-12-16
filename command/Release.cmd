@echo off
rem Writes a new version into the project and prints the Git commands. Runs no Git itself.
call "%~dp0..\tools\run.cmd" release.py bump %*
