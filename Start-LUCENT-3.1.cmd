@echo off
setlocal
set "LUCENT_EXE=%~dp0lucent-obsidian.exe"
if not exist "%LUCENT_EXE%" (echo Extract the ZIP before starting Lucent. & pause & exit /b 1)
if not defined LOCALAPPDATA (echo Windows did not provide LOCALAPPDATA. & pause & exit /b 1)
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; foreach ($p in (Get-Process -Name lucent,lucent-obsidian,lucent-optimized -ErrorAction SilentlyContinue)) { if (-not $p.HasExited) { exit 10 } }; exit 0"
if errorlevel 10 (echo Exit the running Lucent from its menu, then start this version. & pause & exit /b 10)
if errorlevel 1 (echo Could not check whether Lucent is running. & pause & exit /b 1)
set "LUCENT_PROFILE_ROOT=%LOCALAPPDATA%\LucentObsidianLYTest"
if not exist "%LUCENT_PROFILE_ROOT%\Roaming\" mkdir "%LUCENT_PROFILE_ROOT%\Roaming"
if not exist "%LUCENT_PROFILE_ROOT%\Local\" mkdir "%LUCENT_PROFILE_ROOT%\Local"
if not exist "%LUCENT_PROFILE_ROOT%\Roaming\.lucent-test-profile" (
  >"%LUCENT_PROFILE_ROOT%\Roaming\.lucent-test-profile" echo Lucent Obsidian LY profile
)
if not exist "%LUCENT_PROFILE_ROOT%\Roaming\.lucent-test-profile" (echo Could not create the Lucent profile. & pause & exit /b 1)
if not exist "%LUCENT_PROFILE_ROOT%\Local\" (echo Could not create the separate local settings folder. & pause & exit /b 1)
start "" /D "%~dp0." "%LUCENT_EXE%"
if errorlevel 1 (echo Could not start Lucent. & pause & exit /b 1)
exit /b 0
