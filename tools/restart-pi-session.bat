@echo off
rem Restarts the pi session process so it re-reads ~/.pi/agent/models.json
rem (e.g. after enabling "image" input for a model). Double-click or run
rem from a terminal. Pass -DryRun to only see what would be killed.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0restart-pi-session.ps1" %*
pause