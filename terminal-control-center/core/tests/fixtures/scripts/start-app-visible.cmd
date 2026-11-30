@echo off
REM Double-click to start this checkout's servers in VISIBLE log windows (also logged to file).
pwsh -NoProfile -ExecutionPolicy Bypass -File "%~dp0start-app.ps1" -Visible
if errorlevel 1 pause
