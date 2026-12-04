@echo off
rem The launcher hides this window once it is running. If it stays open, it shows why the launcher could not start.
start "VIctory launcher" powershell -NoProfile -NoExit -ExecutionPolicy Bypass -File "%~dp0VIctory.ps1"
