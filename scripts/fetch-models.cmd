@echo off
rem Downloads the AI models (about 420 MB). Double-click to run.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0fetch-models.ps1"
pause
