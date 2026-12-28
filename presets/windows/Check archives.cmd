@echo off
rem Validate every archive of the selected game and read samples back.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" check --game %ANNO_GAME% --deep 3 %*
set "RC=%errorlevel%"
echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" check --game %ANNO_GAME% --chain %*
set "RC2=%errorlevel%"
if %RC2% GTR %RC% set "RC=%RC2%"
echo.
echo Exit code %RC%  ^(0 = clean, 2 = something needs attention^)
echo.
pause
exit /b %RC%
