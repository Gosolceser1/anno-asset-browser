@echo off
rem Launch choice: graphical UI or the console action menu.
setlocal EnableExtensions
cd /d "%~dp0"
title Anno Asset Browser
if not exist "app\anno_rda_gui.py" (
    echo app\anno_rda_gui.py is missing.
    echo.
    echo If you opened this file from inside a ZIP archive, close it first.
    echo Extract the whole archive to a normal folder, then run this file there.
    pause
    exit /b 1
)
if /i "%~1"=="--gui" goto gui
if /i "%~1"=="--console" goto console

:choice
cls
echo ================================================================
echo    Anno Asset Browser
echo ================================================================
echo.
echo    1   Graphical UI   (recommended)
echo    2   Console menu   (scripted actions)
echo    Q   Quit
echo.
choice /c 12Q /n /m "Choose [1/2/Q]: "
if errorlevel 3 exit /b 0
if errorlevel 2 goto console
goto gui

:gui
call "%~dp0anno-rda-gui.cmd"
exit /b 0

:console
call "%~dp0scripts\windows\console-menu.cmd"
exit /b %errorlevel%
