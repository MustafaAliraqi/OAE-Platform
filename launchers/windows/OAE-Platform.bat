@echo off
setlocal
cd /d "%~dp0"

if not exist "%~dp0oae.exe" (
    echo OAE Platform executable was not found.
    echo Extract the complete portable package before running this launcher.
    pause
    exit /b 1
)

"%~dp0oae.exe"
set "EXIT_CODE=%ERRORLEVEL%"
echo.
echo OAE Platform has closed.
pause
exit /b %EXIT_CODE%
