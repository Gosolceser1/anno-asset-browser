@echo off
rem Extract only what the patch archives added or replaced, for the selected game.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "DEFAULT=%ROOT%\out\Anno%ANNO_GAME%-PatchChanges"
set "OUT=%DEFAULT%"
echo.
set /p "OUT=Output folder [%DEFAULT%]: "
set "OUT=%OUT:"=%"

echo.
echo   Game %ANNO_GAME% patch changes  -^>  "%OUT%"
echo   Only files a patch archive added or replaced.
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" --game %ANNO_GAME% --out "%OUT%" --changed-only %*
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
