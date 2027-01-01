@echo off
rem Builds build\planet.exe: see build.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1" %*
