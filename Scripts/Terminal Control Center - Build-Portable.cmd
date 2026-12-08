@echo off
rem Installs Terminal Control Center: builds the release exe, swaps it into D:\Apps\Fuzen\Terminal Control Center (or the
rem folder given as its argument), starts it, and adds its Start menu shortcut. A copy already running quits first, unless
rem runs are in progress: then nothing is replaced. Run it again to update. Uninstall.cmd takes it away.
setlocal
set "installFolder=%~1"
if "%installFolder%"=="" set "installFolder=D:\Apps\Fuzen\Terminal Control Center"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\..\Publish-Portable.ps1" -Project "%~dp0.." -AppName "Terminal Control Center" -Destination "%installFolder%" || exit /b 1
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut([IO.Path]::Combine([Environment]::GetFolderPath('Programs'), 'Terminal Control Center.lnk')); $shortcut.TargetPath = Join-Path $env:installFolder 'TerminalControlCenter.exe'; $shortcut.WorkingDirectory = $env:installFolder; $shortcut.Save()" || exit /b 1
echo Added Terminal Control Center to the Start menu.
