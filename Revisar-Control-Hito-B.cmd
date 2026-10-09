@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\cc-manual-review.ps1" -Milestone B -Adaptive -CommonMinimum %*
