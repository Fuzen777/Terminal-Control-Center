@echo off
rem Removes Shirei: its Start menu shortcut, its entry among Windows' startup apps, and its install folder
rem (D:\Apps\Fuzen\Shirei, or the folder given as its argument). Its data stays, in
rem %LocalAppData%\io.github.fuzen777.shirei: settings, history and registry snapshots.
setlocal
set "installFolder=%~1"
if "%installFolder%"=="" set "installFolder=D:\Apps\Fuzen\Shirei"

tasklist /FI "IMAGENAME eq Shirei.exe" | find /I "Shirei.exe" >nul
if not errorlevel 1 (
    echo Quit Shirei from its tray icon first, then run this again.
    exit /b 1
)

reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "Shirei" /f >nul 2>&1
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" /v "Shirei" /f >nul 2>&1
del "%APPDATA%\Microsoft\Windows\Start Menu\Programs\Shirei.lnk" >nul 2>&1
if exist "%installFolder%\Shirei.exe" rmdir /s /q "%installFolder%"

echo Shirei was removed. Its data is kept in %LOCALAPPDATA%\io.github.fuzen777.shirei.
