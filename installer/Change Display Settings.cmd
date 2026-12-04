@echo off
title VIctory - Display Settings
set "OUT=%~dp0_victory-logs\display-settings.cmd"
echo.
echo  RESOLUTION                                   (lower = faster)
echo    1  1080p native (no upscaling)
echo    2  1080p upscaled to 1440p (FSR)
echo    3  1440p native (no upscaling)
echo    4  1080p upscaled to 4K (FSR Performance)   [default, fastest]
echo    5  1440p upscaled to 4K (FSR Quality)       sharper, slower in busy areas
choice /c 12345 /n /m "  Pick 1-5: "
set R=%ERRORLEVEL%
echo.
echo  WINDOW
echo    1  Windowed            2  Borderless fullscreen   (Alt+Enter or F11 switches in game)
choice /c 12 /n /m "  Pick 1-2: "
set W=%ERRORLEVEL%
echo.
echo  GRAPHICS QUALITY
echo    1  Low   2  Medium   3  Console (default)   4  High
choice /c 1234 /n /m "  Pick 1-4: "
set G=%ERRORLEVEL%

> "%OUT%" echo @rem written by "Change Display Settings.cmd"
if %R%==1 (>>"%OUT%" echo set VICTORY_FSR_4K=0& >>"%OUT%" echo set VICTORY_OUTPUT=1920x1080& >>"%OUT%" echo set VICTORY_RENDER_SCALE=1.0)
if %R%==2 (>>"%OUT%" echo set VICTORY_FSR_4K=ultra& >>"%OUT%" echo set VICTORY_OUTPUT=2560x1440)
if %R%==3 (>>"%OUT%" echo set VICTORY_FSR_4K=0& >>"%OUT%" echo set VICTORY_OUTPUT=2560x1440& >>"%OUT%" echo set VICTORY_RENDER_SCALE=1.0)
if %R%==4 (>>"%OUT%" echo set VICTORY_FSR_4K=performance)
if %R%==5 (>>"%OUT%" echo set VICTORY_FSR_4K=quality)
if %W%==2 (>>"%OUT%" echo set VICTORY_WINDOW_MODE=borderless)
if %G%==1 >>"%OUT%" echo set VICTORY_GRAPHICS=low
if %G%==2 >>"%OUT%" echo set VICTORY_GRAPHICS=medium
if %G%==3 >>"%OUT%" echo set VICTORY_GRAPHICS=console
if %G%==4 >>"%OUT%" echo set VICTORY_GRAPHICS=high
echo.
echo  Saved. Every "Play" launcher uses these settings from now on.
echo  (Run this again any time to change them.)
pause
