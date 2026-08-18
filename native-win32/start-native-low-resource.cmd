@echo off
setlocal

set "BASE_DIR=%~dp0"
set "NATIVE_DIR=%BASE_DIR%resources\native-win32"
set "NATIVE_EXE=%NATIVE_DIR%\RadialNative.exe"
set "USER_CONFIG_DIR=%APPDATA%\radial-joystick-helper"
set "DEFAULT_CONFIG_DIR=%BASE_DIR%resources\native-win32\config"
set "RADIAL_CONFIG_DIR="

if not exist "%NATIVE_EXE%" exit /b 1

call :UseConfigDirIfComplete "%USER_CONFIG_DIR%"
if not defined RADIAL_CONFIG_DIR call :UseConfigDirIfComplete "%DEFAULT_CONFIG_DIR%"

if not defined RADIAL_CONFIG_DIR exit /b 2

if /i "%~1"=="--dry-run" (
  echo NATIVE_EXE=%NATIVE_EXE%
  echo RADIAL_CONFIG_DIR=%RADIAL_CONFIG_DIR%
  exit /b 0
)

start "" /D "%NATIVE_DIR%" "%NATIVE_EXE%"
endlocal
exit /b 0

:UseConfigDirIfComplete
if defined RADIAL_CONFIG_DIR exit /b 0
set "CANDIDATE_CONFIG_DIR=%~1"
if exist "%CANDIDATE_CONFIG_DIR%\user-config.json" if exist "%CANDIDATE_CONFIG_DIR%\theme-config.json" if exist "%CANDIDATE_CONFIG_DIR%\app-settings.json" set "RADIAL_CONFIG_DIR=%CANDIDATE_CONFIG_DIR%"
exit /b 0
