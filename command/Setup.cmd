@echo off
rem Prepares this computer for building: finds the tools and installs the missing ones.
call "%~dp0..\tools\windows.cmd" setup %*
