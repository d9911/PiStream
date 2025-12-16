@echo off
rem Prepares this computer for building and shows which tools are missing.
call "%~dp0..\tools\run.cmd" project.py setup %*
