@echo off
rem Removes Terminal Control Center: its Start menu shortcut, its entry among Windows' startup apps, and its install folder
rem (D:\Apps\Fuzen\Terminal Control Center, or the folder given as its argument). Its data stays, in
rem %LocalAppData%\io.github.fuzen777.terminal-control-center: settings, history and registry snapshots.
setlocal
set "installFolder=%~1"
if "%installFolder%"=="" set "installFolder=D:\Apps\Fuzen\Terminal Control Center"

tasklist /FI "IMAGENAME eq TerminalControlCenter.exe" | find /I "TerminalControlCenter.exe" >nul
if not errorlevel 1 (
    echo Quit Terminal Control Center from its tray icon first, then run this again.
    exit /b 1
)

reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "Terminal Control Center" /f >nul 2>&1
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" /v "Terminal Control Center" /f >nul 2>&1
del "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Terminal Control Center.lnk" >nul 2>&1
if exist "%installFolder%\TerminalControlCenter.exe" rmdir /s /q "%installFolder%"

echo Terminal Control Center was removed. Its data is kept in %LOCALAPPDATA%\io.github.fuzen777.terminal-control-center.
