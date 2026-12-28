@echo off
rem Blender-oriented subset for the selected game (ANNO_GAME, default 117).
rem ALL object assets (large): every .cfg/.rdm/.ifo/.fc/.prp and .dds texture.
setlocal EnableExtensions
cd /d "%~dp0..\.."
set "ROOT=%CD%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "DEFAULT=%ROOT%\out\Anno%ANNO_GAME%-Blender"
set "OUT=%DEFAULT%"
echo.
set /p "OUT=Output folder [%DEFAULT%]: "
set "OUT=%OUT:"=%"

echo.
echo   Game %ANNO_GAME%  -^>  "%OUT%"
echo   Profile: blender  (ALL objects/props + textures; large)
echo.

call "%ROOT%\scripts\windows\rda-extract.cmd" --game %ANNO_GAME% --out "%OUT%" --profile blender %*
set "RC=%errorlevel%"

echo.
if "%RC%"=="0" (
    echo Done. Folder: "%OUT%"
    echo In the Blender add-on, set the "rda path" to: "%OUT%"
    echo It also needs rdm4, texconv, FileDBReader and AnnoFCConverter installed.
    echo Island import is separate: --profile blender-islands --unpack-a7m
) else (
    echo Finished with exit code %RC% ^(see the log in the output folder^).
)
echo.
pause
exit /b %RC%
