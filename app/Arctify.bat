@echo off
powershell -ExecutionPolicy Bypass -File "%~dp0run.ps1" -new_theme -block_update_on
pause
