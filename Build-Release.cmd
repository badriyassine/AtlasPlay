@echo off
setlocal EnableExtensions
cd /d "%~dp0"
title AtlasPlay - Windows release
set "ROOT=%CD%"
set "CARGO_TARGET_DIR=%ROOT%\target"
if not defined CARGO_BUILD_JOBS set "CARGO_BUILD_JOBS=3"
set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc"
set "CARGO_BUILD_TARGET="
set "NSIS=makensis.exe"
if exist "%ProgramFiles(x86)%\NSIS\makensis.exe" set "NSIS=%ProgramFiles(x86)%\NSIS\makensis.exe"
if exist "%ProgramFiles%\NSIS\makensis.exe" set "NSIS=%ProgramFiles%\NSIS\makensis.exe"
set "PY=python"
where py.exe >nul 2>&1 && set "PY=py -3"
%PY% -c "import sys; assert sys.version_info >= (3,9)" || goto :fail
"%NSIS%" /VERSION || goto :fail
node -e "if(Number(process.versions.node.split('.')[0])<24 || process.arch!=='x64') process.exit(1)" || goto :fail
cd /d "%ROOT%\source\AtlasPlay" || goto :fail
call npm.cmd --prefix ui ci --no-audit --no-fund || goto :fail
node tools\preview.mjs --external || goto :fail
call npm.cmd run test:atlas || goto :fail
call npm.cmd --prefix ui run build:release || goto :fail
cargo test --locked --release -p westplay-app --bin westplay --features tauri/custom-protocol -- update:: || goto :fail
cargo build --locked --release -p westplay-app -p westplay-plugin -p westplay-probe -p westplay-maps --features tauri/custom-protocol || goto :fail
cd /d "%ROOT%" || goto :fail
%PY% package.py --msvc || goto :fail
"%NSIS%" /V2 installer.nsi || goto :fail
set "VERSION="
set /p VERSION=<"source\AtlasPlay\atlas-version.txt"
if not defined VERSION goto :fail
copy /Y "AtlasPlay-Setup.exe" "AtlasPlay-%VERSION%-Setup.exe" >nul || goto :fail
copy /Y "stage\Source\AtlasPlay-Source.zip" "AtlasPlay-%VERSION%-Source.zip" >nul || goto :fail
echo Publish v%VERSION% with AtlasPlay-%VERSION%-Setup.exe and AtlasPlay-%VERSION%-Source.zip
exit /b 0
:fail
echo Build failed. See BUILD-WINDOWS.md for requirements.
exit /b 1
