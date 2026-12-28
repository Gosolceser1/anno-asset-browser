@echo off
rem Show every archive layer of one virtual path, for the selected game.
rem Usage:  "Inspect a path.cmd" data/base/config/export/main/asset/assets.xml
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "VP=%~1"
if "%VP%"=="" set /p "VP=Virtual path: "
if "%VP%"=="" exit /b 0

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" stat --game %ANNO_GAME% "%VP%" -d "%ROOT%\out\Anno%ANNO_GAME%" %2 %3
set "RC=%errorlevel%"
echo.
pause
exit /b %RC%
