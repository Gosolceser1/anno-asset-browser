@echo off
rem Check an extracted folder against the selected game's index, or (when the
rem folder has a run manifest) against exactly what that run wrote.
rem Usage:  "Verify extraction.cmd"                    -> checks .\Anno<game>
rem         "Verify extraction.cmd" D:\Anno1800        -> checks that folder
rem         "Verify extraction.cmd" D:\Anno1800 --quick
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "DIR=%~1"
if "%DIR%"=="" set /p "DIR=Extracted folder [%ROOT%\out\Anno%ANNO_GAME%]: "
if not defined DIR set "DIR=%ROOT%\out\Anno%ANNO_GAME%"
if not exist "%ROOT%\reports" mkdir "%ROOT%\reports"

echo.
echo   Verifying "%DIR%"  (game %ANNO_GAME%)
echo   With a manifest: exactly what that run wrote.
echo   Without one: the whole game view, so a partial extract shows as missing.
echo   Missing = a patch should have added it, extra = a patch deleted it,
echo   differs = a patch replaced it.
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" verify --game %ANNO_GAME% --dir "%DIR%" --report "%ROOT%\reports\diffs-%ANNO_GAME%.tsv" --manifest %2 %3 %4
set "RC=%errorlevel%"

echo.
echo Report: "%ROOT%\reports\diffs-%ANNO_GAME%.tsv"
echo.
pause
exit /b %RC%
