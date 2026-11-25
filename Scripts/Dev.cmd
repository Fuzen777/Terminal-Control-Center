@echo off
rem Starts the app in development, with its own identifier and data folder so it runs beside an installed copy: the UI
rem reloads live, and Rust changes rebuild and restart the app.
cd /d "%~dp0..\terminal-control-center" || exit /b 1
call npm run tauri dev -- --config src-tauri/tauri.dev.conf.json
