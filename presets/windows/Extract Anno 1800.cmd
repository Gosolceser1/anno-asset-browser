@echo off
rem Extract all of Anno 1800 into a folder next to this script.
rem Extra arguments are passed through, e.g.:
rem   "Extract Anno 1800.cmd" --archives "data*"
rem   "Extract Anno 1800.cmd" --dry-run
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
set "DEFAULT=%ROOT%\out\Anno1800"
set "OUT=%DEFAULT%"
echo.
set /p "OUT=Output folder [%DEFAULT%]: "
set "OUT=%OUT:"=%"

echo.
echo   Anno 1800  -^>  "%OUT%"
echo   Load order comes from maindata\file.db, data0 ... data33.
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" --game 1800 --out "%OUT%" %*
set "RC=%errorlevel%"

echo.
if "%RC%"=="0" (
    echo Done. Folder: "%OUT%"
) else (
    echo Finished with exit code %RC% ^(see the log in the output folder^).
)
echo.
pause
exit /b %RC%
