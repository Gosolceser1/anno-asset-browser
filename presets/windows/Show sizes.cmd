@echo off
rem Folder sizes and largest files of the merged game view.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" sizes --game %ANNO_GAME% --depth 2 --top 30 %*
set "RC=%errorlevel%"
echo.
pause
exit /b %RC%
