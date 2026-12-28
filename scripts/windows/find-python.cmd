@echo off
rem Find a Python that really runs and is new enough (3.10+). Sets PYCON (a
rem console command) and PYGUI (its windowless twin); exit code 1 when none is
rem found. A "py" without any Python behind it and the Microsoft Store
rem placeholder "python" both exist on many PCs, so each one is tried. A Python
rem that already has Pillow wins.
set "PYCON="
set "PYGUI="
set "PYFALLBACK="
set "PYFALLBACKGUI="
set "PYTEST=import sys; sys.exit(sys.version_info < (3, 10))"
py -3 -c "%PYTEST%" >nul 2>nul
if errorlevel 1 goto :path
set "PYFALLBACK=py -3"
set "PYFALLBACKGUI=py -3"
where pyw >nul 2>nul
if not errorlevel 1 set "PYFALLBACKGUI=pyw -3"
py -3 -c "import PIL" >nul 2>nul
if not errorlevel 1 goto :fallback

:path
for /f "delims=" %%P in ('where python 2^>nul') do if not defined PYCON call :try "%%P"
if defined PYCON exit /b 0

:fallback
if not defined PYFALLBACK exit /b 1
set PYCON=%PYFALLBACK%
set PYGUI=%PYFALLBACKGUI%
exit /b 0

:try
%1 -c "%PYTEST%" >nul 2>nul
if errorlevel 1 exit /b 0
set PYTWIN=%1
if exist "%~dp1pythonw.exe" set PYTWIN="%~dp1pythonw.exe"
if not defined PYFALLBACKGUI set PYFALLBACKGUI=%PYTWIN%
if not defined PYFALLBACK set PYFALLBACK=%1
%1 -c "import PIL" >nul 2>nul
if errorlevel 1 exit /b 0
set PYCON=%1
set PYGUI=%PYTWIN%
exit /b 0
