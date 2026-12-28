@echo off
rem Check that every .cfg in an extraction has the .rdm/.dds/.ifo/.fc it references.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "DEFAULT=%ROOT%\out\Anno%ANNO_GAME%-Blender"
set "DIR=%~1"
if "%DIR%"=="" set /p "DIR=Extracted folder [%DEFAULT%]: "
if not defined DIR set "DIR=%DEFAULT%"

echo.
call "%ROOT%\scripts\windows\rda-extract.cmd" blendercheck --game %ANNO_GAME% --dir "%DIR%" %2 %3 %4 %5 %6 %7 %8 %9
set "RC=%errorlevel%"
echo.
if "%RC%"=="0" (
    echo Every .cfg reference that ships with the game is present.
) else (
    echo Missing references above; the Blender import will fail on those.
)
echo.
pause
exit /b %RC%
