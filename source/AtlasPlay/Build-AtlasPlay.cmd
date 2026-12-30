@echo off
setlocal EnableExtensions
cd /d "%~dp0"
title AtlasPlay - Windows x64 build
set "CARGO_TARGET_DIR=%CD%\target"
if not defined CARGO_BUILD_JOBS set "CARGO_BUILD_JOBS=2"
if not defined RUSTUP_TOOLCHAIN set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc"

echo [1/5] Checking Node 24, npm and the Windows Rust toolchain...
where node >nul 2>&1 || goto :requirements
where npm.cmd >nul 2>&1 || goto :requirements
where cargo >nul 2>&1 || goto :requirements
node -e "if(Number(process.versions.node.split('.')[0])<24 || process.arch!=='x64')process.exit(1)" || goto :requirements
rustc -vV | findstr /C:"host: x86_64-pc-windows-msvc" >nul || goto :requirements
cargo --version || goto :requirements

echo [2/5] Checking AtlasPlay controls and loading locked dependencies...
node tools\preview.mjs --external || goto :fail
call npm.cmd run test:atlas || goto :fail
call npm.cmd ci --ignore-scripts --no-audit --no-fund || goto :fail
call npm.cmd --prefix ui ci --no-audit --no-fund || goto :fail

echo [3/5] Running the dashboard tests and building the UI...
call npm.cmd --prefix ui test -- --maxWorkers=2 src/cabin/state/apps.test.ts src/cabin/state/connectHost.test.ts src/cabin/state/navigation.test.ts src/cabin/state/store.test.ts src/cabin/dashboard/nowPlaying.test.ts src/shared/icons.test.ts src/hostScripts.test.ts src/spotifyPage.test.ts || goto :fail
call npm.cmd --prefix ui run build:release || goto :fail
if not exist "ui\dist\cabin.html" goto :fail

echo [4/5] Building the plugin, screen probe and maps for Windows x64...
cargo build --locked --release -p westplay-plugin -p westplay-probe -p westplay-maps || goto :fail
for %%F in (westplay.dll westplay-probe.exe westplay-maps.exe) do if not exist "target\release\%%F" goto :fail

echo [5/5] Building the companion and installer...
pushd app || goto :fail
call "..\node_modules\.bin\tauri.cmd" build --config tauri.release.conf.json
set "BUILD_RESULT=%ERRORLEVEL%"
popd
if not "%BUILD_RESULT%"=="0" goto :fail
if not exist "target\release\bundle\nsis\*setup.exe" goto :fail
echo.
echo Installer ready. Close the game and any running copy of WestPlay before setup.
for %%F in ("target\release\bundle\nsis\*setup.exe") do echo %%~fF
if not defined CI pause
exit /b 0

:requirements
echo.
echo Install Node.js 24 x64, Rust stable x64 MSVC, and the Visual Studio C++ desktop build tools.
echo Open START-HERE.txt for setup links. Reopen the command prompt after installation.
goto :finishError
:fail
echo.
echo Build failed. See the first error above. No game installation was started.
:finishError
if not defined CI pause
exit /b 1
