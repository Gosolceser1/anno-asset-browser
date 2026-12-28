@echo off
rem Numbered menu. Every action applies to the selected game; G switches game.
setlocal EnableExtensions
set "ROOT=%~dp0..\.."
cd /d "%ROOT%"
if "%ANNO_GAME%"=="" set "ANNO_GAME=117"
set "blanks=0"
call :setlabel

:menu
cls
echo ================================================================
echo    Anno Asset Browser
echo    game: %GAME_LABEL%          [ G changes game ]
echo ================================================================
echo.
echo    0   Graphical UI (opens a window)
echo.
echo   EXTRACT
echo    1   Extract this game - everything
echo    2   Browse Blender assets                  (preview, pick object/folder)
echo    3   Extract this game - only what patches changed
echo    4   Dry run - what would be written, no bytes copied
echo.
echo   INSPECT
echo    5   Show the archive load order
echo    6   Profiles, with file counts and sizes
echo    7   Find an asset in the archives
echo    8   Inspect every layer of one path
echo    9   Check that every archive reads cleanly
echo   10   Folder sizes - what is big
echo.
echo   ANALYSE
echo   11   What patches replace (HTML report)
echo   12   Verify an extraction against the game's index
echo   13   Open the README
echo   14   Check Blender files
echo   15   Extract ALL Blender assets (large)
echo.
echo    G   Change game      (now %ANNO_GAME%)
echo    Q   Quit
echo.
set "pick=__none__"
set /p "pick=Choose: "
if "%pick%"=="__none__" goto blankpick
set "blanks=0"

if /i "%pick%"=="0" ( call "%ROOT%\anno-rda-gui.cmd" & goto menu )
if /i "%pick%"=="1" ( call "%ROOT%\presets\windows\Extract this game.cmd" & goto menu )
if /i "%pick%"=="2" ( call "%ROOT%\presets\windows\Extract for Blender.cmd" & goto menu )
if /i "%pick%"=="3" ( call "%ROOT%\presets\windows\Extract patch changes.cmd" & goto menu )
if /i "%pick%"=="4" ( call "%ROOT%\scripts\windows\rda-extract.cmd" --game %ANNO_GAME% --dry-run & pause & goto menu )
if /i "%pick%"=="5" ( call "%ROOT%\presets\windows\Show load order.cmd" & goto menu )
if /i "%pick%"=="6" ( call "%ROOT%\presets\windows\Show profiles.cmd" & goto menu )
if /i "%pick%"=="7" ( call "%ROOT%\presets\windows\Find an asset.cmd" & goto menu )
if /i "%pick%"=="8" ( call "%ROOT%\presets\windows\Inspect a path.cmd" & goto menu )
if /i "%pick%"=="9" ( call "%ROOT%\presets\windows\Check archives.cmd" & goto menu )
if /i "%pick%"=="10" ( call "%ROOT%\presets\windows\Show sizes.cmd" & goto menu )
if /i "%pick%"=="11" ( call "%ROOT%\presets\windows\Show overwrites.cmd" & goto menu )
if /i "%pick%"=="12" ( call "%ROOT%\presets\windows\Verify extraction.cmd" & goto menu )
if /i "%pick%"=="13" ( start "" notepad "%ROOT%\README.md" & goto menu )
if /i "%pick%"=="14" ( call "%ROOT%\presets\windows\Check Blender files.cmd" & goto menu )
if /i "%pick%"=="15" ( call "%ROOT%\presets\windows\Extract all Blender assets.cmd" & goto menu )
if /i "%pick%"=="G" goto pickgame
if /i "%pick%"=="Q" exit /b 0
goto menu

:blankpick
set /a blanks+=1
if %blanks% GEQ 5 exit /b 0
goto menu

:pickgame
cls
echo   Which game?
echo.
echo     1   Anno 117: Pax Romana      (~156 GiB of archives)
echo     2   Anno 1800                 (~75 GiB of archives)
echo     3   Anno 2070                 (RDA v2.0)
echo.
set "choice=__none__"
set /p "choice=Game [1-3]: "
if "%choice%"=="__none__" goto menu
set "blanks=0"
if "%choice%"=="1" set "ANNO_GAME=117"
if "%choice%"=="2" set "ANNO_GAME=1800"
if "%choice%"=="3" set "ANNO_GAME=2070"
call :setlabel
goto menu

:setlabel
if "%ANNO_GAME%"=="117" set "GAME_LABEL=Anno 117: Pax Romana"
if "%ANNO_GAME%"=="1800" set "GAME_LABEL=Anno 1800"
if "%ANNO_GAME%"=="2070" set "GAME_LABEL=Anno 2070"
if not defined GAME_LABEL set "GAME_LABEL=game %ANNO_GAME%"
exit /b 0
