@echo off
rem CLI passthrough:  rda-extract.cmd <command> [options]
rem Examples:        rda-extract.cmd order --game 117 --counts
rem                  rda-extract.cmd --game 117 --out D:\Anno117
setlocal EnableExtensions
cd /d "%~dp0..\.."
if not exist "app\anno_rda_extract.py" (
    echo app\anno_rda_extract.py is missing.
    echo.
    echo If you opened this file from inside a ZIP archive, close it first.
    echo Extract the whole archive to a normal folder, then run this file there.
    exit /b 1
)
call "%~dp0find-python.cmd"
if errorlevel 1 goto :missing
%PYCON% "app\anno_rda_extract.py" %*
exit /b

:missing
echo Python 3.10 or newer was not found.
echo Install it from https://www.python.org/downloads/ and tick "Add python.exe to PATH".
pause
exit /b 1
