@echo off
rem Formatting, Clippy and tests.
call "%~dp0..\tools\run.cmd" project.py check %*
