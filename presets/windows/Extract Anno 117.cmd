@echo off
rem Extract all of Anno 117 into a folder next to this script.
rem Extra arguments are passed through, e.g.:
rem   "Extract Anno 117.cmd" --dry-run
rem   "Extract Anno 117.cmd" --include data/graphics --ext dds,rdm
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
set "DEFAULT=%ROOT%\out\Anno117"
set "OUT=%DEFAULT%"
echo.
set /p "OUT=Output folder [%DEFAULT%]: "
set "OUT=%OUT:"=%"

echo.
echo   Anno 117: Pax Romana  -^>  "%OUT%"
echo   Load order comes from maindata\file_h.db, patchfiles last.
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" --game 117 --out "%OUT%" %*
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
