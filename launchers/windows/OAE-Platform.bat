@echo off
setlocal
cd /d "%~dp0"
if not exist "%~dp0oae-app-server.exe" (
  echo OAE Platform GUI server was not found. Extract the complete package first.
  pause
  exit /b 1
)
start "" "http://127.0.0.1:8765"
"%~dp0oae-app-server.exe"
set "EXIT_CODE=%ERRORLEVEL%"
echo.
echo OAE Platform GUI server has closed.
pause
exit /b %EXIT_CODE%
