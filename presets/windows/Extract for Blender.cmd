@echo off
rem Open the Blender asset browser: preview, pick a building/folder, extract only its dependencies.
setlocal EnableExtensions
cd /d "%~dp0..\.."
call "%~dp0..\..\anno-rda-gui.cmd" --browse %*
