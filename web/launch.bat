@echo off
rem Opens the GX-84 calculator in its own small app window (no tabs or address bar).
set "PAGE=%~dp0index.html"
set "PROFILE=%LOCALAPPDATA%\GX84Calc"
set "ARGS=--app="file:///%PAGE:\=/%" --window-size=400,880 --user-data-dir="%PROFILE%" --no-first-run"
for %%B in (
  "%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe"
  "%ProgramFiles%\Microsoft\Edge\Application\msedge.exe"
  "%LOCALAPPDATA%\BraveSoftware\Brave-Browser\Application\brave.exe"
  "%ProgramFiles%\BraveSoftware\Brave-Browser\Application\brave.exe"
  "%LOCALAPPDATA%\Google\Chrome\Application\chrome.exe"
  "%ProgramFiles%\Google\Chrome\Application\chrome.exe"
) do if exist %%B (start "" %%B %ARGS% & exit /b)
start "" "%PAGE%"
