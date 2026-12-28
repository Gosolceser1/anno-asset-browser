@echo off
rem List the built-in selection profiles for the selected game, with counts and sizes.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" profiles --game %ANNO_GAME% --estimate %*
set "RC=%errorlevel%"
echo.
pause
exit /b %RC%
