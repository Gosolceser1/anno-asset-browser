@echo off
rem Show the archive load order the selected game uses (ANNO_GAME, default 117).
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" order --game %ANNO_GAME% --counts %*
set "RC=%errorlevel%"
echo.
echo   Switch game with launcher.cmd --console, or:  set ANNO_GAME=1800
echo.
pause
exit /b %RC%
