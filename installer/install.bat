@echo off
title NEXUS Installer

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1"

echo.
if errorlevel 1 (
    echo Installation failed. See the error above.
) else (
    echo Installation completed.
)

echo.
pause
