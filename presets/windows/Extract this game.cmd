@echo off
rem Extract everything for the selected game (ANNO_GAME, default 117).
rem Switch game with launcher.cmd --console, or:  set ANNO_GAME=1800  then run this.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "DEFAULT=%ROOT%\out\Anno%ANNO_GAME%"
set "OUT=%DEFAULT%"
echo.
set /p "OUT=Output folder [%DEFAULT%]: "
set "OUT=%OUT:"=%"

echo.
echo   Game %ANNO_GAME%  -^>  "%OUT%"
echo   Load order comes from the game's own index, patchfiles last.
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" --game %ANNO_GAME% --out "%OUT%" %*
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
