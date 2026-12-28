@echo off
rem Ejecuta comprobar.ps1 solo en esta ventana; no cambia la configuracion de Windows.
setlocal
set "PSModulePath="
chcp 65001 >nul
if not exist "%~dp0comprobar.ps1" (
  echo Primero extrae todo el ZIP en una carpeta.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0comprobar.ps1" -Corpus "%~1"
echo.
pause
