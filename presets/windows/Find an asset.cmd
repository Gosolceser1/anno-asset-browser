@echo off
rem Search every archive of the selected game for a path substring or glob.
rem Usage:  "Find an asset.cmd" island
rem         "Find an asset.cmd" *.a7m
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "PAT=%~1"
if "%PAT%"=="" set /p "PAT=Search for (substring or glob): "
if "%PAT%"=="" exit /b 0

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" find --game %ANNO_GAME% "%PAT%" --layers %2 %3 %4
set "RC=%errorlevel%"
echo.
pause
exit /b %RC%
