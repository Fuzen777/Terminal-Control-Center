@echo off
rem Builds the release app, TerminalControlCenter.exe, without an installer, in the Rust build folder's release folder
rem (see AGENTS.md).
cd /d "%~dp0..\terminal-control-center" || exit /b 1
call npm run tauri build -- --no-bundle
