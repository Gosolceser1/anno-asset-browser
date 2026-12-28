@echo off
rem Show what later archives replace or delete, for the selected game.
rem Writes an HTML report and opens it; the console also prints the table.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "REPORTS=%ROOT%\reports"
if not exist "%REPORTS%" mkdir "%REPORTS%"
set "HTML=%REPORTS%\overwrites-%ANNO_GAME%.html"

echo.
echo   What patches replace  -  game %ANNO_GAME%
echo.
echo     1   all archives (full report)
echo     2   only the newest archive
echo     3   name one archive
echo     4   trace one file as well
echo.
set "mode="
set /p "mode=Choose [1-4, default 1]: "
set "ARGS="
if "%mode%"=="2" set "ARGS=--focus latest"
if "%mode%"=="3" set /p "ARCH=Archive name: "
if "%mode%"=="3" if defined ARCH set ARGS=--focus "%ARCH%"
if "%mode%"=="4" set /p "TRACE=Virtual path: "
if "%mode%"=="4" if defined TRACE set ARGS=--focus latest --trace "%TRACE%"

set "OPEN=--open"
if not "%ANNO_NOOPEN%"=="" set "OPEN="

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" overwrites --game %ANNO_GAME% --html "%HTML%" --content-diffs --visual-diffs %OPEN% %ARGS% %*
set "RC=%errorlevel%"

echo.
echo Report: "%HTML%"
echo.
pause
exit /b %RC%
