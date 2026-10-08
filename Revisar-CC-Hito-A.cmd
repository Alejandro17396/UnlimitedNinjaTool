@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\cc-manual-review.ps1"
if errorlevel 1 echo No se ha completado la preparacion. No abras el ejecutable directamente.
pause
