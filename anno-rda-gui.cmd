@echo off
rem Open the graphical front-end.
setlocal EnableExtensions
cd /d "%~dp0"
if not exist "app\anno_rda_gui.py" (
    echo app\anno_rda_gui.py is missing.
    echo.
    echo If you opened this file from inside a ZIP archive, close it first.
    echo Extract the whole archive to a normal folder, then run this file there.
    pause
    exit /b 1
)
set "GUI=%~dp0app\anno_rda_gui.py"
rem PYCON runs checks in this console; PYGUI is the windowless twin for the app.
call "%~dp0scripts\windows\find-python.cmd"
if errorlevel 1 goto :missing

rem texconv.exe and rdm4-bin.exe need Microsoft's Visual C++ runtime.
if exist "%SystemRoot%\System32\vcomp140.dll" if exist "%SystemRoot%\System32\msvcp140.dll" goto :deps
echo.
echo The Microsoft Visual C++ runtime is missing. The app starts without it,
echo but converting textures and models will fail. It is a free download:
echo   https://aka.ms/vs/17/release/vc_redist.x64.exe
echo.
pause

:deps
rem The 3D preview and texture thumbnails need Pillow.
%PYCON% -c "import PIL" >nul 2>nul
if not errorlevel 1 goto :launch
echo.
echo The 3D preview and texture thumbnails need the Pillow package,
echo and the Python that runs this app does not have it.
echo.
choice /c YN /n /m "Install Pillow now with pip? [Y/N]: "
if errorlevel 2 goto :launch
%PYCON% -m pip install Pillow
if errorlevel 1 (
    echo.
    echo pip could not install Pillow. The app will start without the 3D preview.
    echo To try again, start this file once more.
    pause
)

:launch
start "" %PYGUI% "%GUI%" %*
exit /b 0

:missing
echo Python 3.10 or newer was not found.
echo Install it from https://www.python.org/downloads/ and tick "Add python.exe to PATH".
pause
exit /b 1
