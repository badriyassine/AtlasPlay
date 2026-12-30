# AtlasPlay release builds

## Publishing the next version from Windows

1. Use this whole source tree. Edit `source/AtlasPlay/atlas-version.txt` to a higher four-part version such as `2.4.1.7`. Keep the repository name unchanged. The launcher, log and NSIS installer read that version. The game's integration version is independent.
2. Use a Windows x64 build machine with Node.js 24 x64 and npm, Rust stable x64 MSVC, Visual Studio C++ Build Tools with a Windows SDK, Python 3.9+ and NSIS 3.11. Run `Build-Release.cmd` at the root. It runs the update tests, compiles the dashboard and builds the update-aware installer. The older development build in the nested folder uses different installer metadata.
3. Test the Windows installer with the games closed. Commit the matching source to your repository. Use [New release](https://github.com/badriyassine/AtlasPlay-2.4.1.5-Source/releases/new) with the tag `v2.4.1.7`. Attach `AtlasPlay-2.4.1.7-Setup.exe` and the matching source archive, then publish it as the latest stable release. Substitute your actual new version throughout.
4. Publish and upload the installer from your own badriyassine account. Leave the repository public. Do not rename an old binary. The updater checks the four-part Windows file version. No separate manifest or client API key is required.

The first version with the update prompt is 2.4.1.6. Older installations require a one-time manual installation. The updater trusts GitHub over HTTPS and checks repository and publisher IDs, the exact installer URL and name, release status, file length, GitHub SHA-256 digest and Windows version. A GitHub digest is an integrity check and does not provide an independent publisher signature. Protect the GitHub account. Moving the repository or changing owners requires a new build.

## Linux cross-build for Windows

The installer uses NSIS 3.11 and the upstream WebView2 detection function. WebView2Loader.dll comes from the locked webview2-com-sys crate. The Edge WebView2 Runtime must be installed on the destination PC.

For the GNU build of AtlasPlay-Setup.exe use the following commands in Bash from this directory on Linux. Prerequisites include npm with Node 24, stable Rust (1.101 was used) with the x86_64-pc-windows-gnu target, MinGW-w64 GCC and binutils, Python 3 and NSIS. Use a clean directory.

    (cd source/AtlasPlay/ui && npm ci && npm run build:release)
    (cd source/AtlasPlay && npm run test:atlas)
    export CARGO_TARGET_DIR="$PWD/target"
    export CARGO_BUILD_TARGET=x86_64-pc-windows-gnu
    export CARGO_PROFILE_RELEASE_OPT_LEVEL=1
    export CARGO_PROFILE_RELEASE_DEBUG=0
    export CARGO_PROFILE_RELEASE_STRIP=symbols
    export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
    export RC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-windres
    export WINDRES=x86_64-w64-mingw32-windres
    (cd source/AtlasPlay && cargo build --locked --release -p westplay-app -p westplay-plugin -p westplay-probe -p westplay-maps --features tauri/custom-protocol)
    python3 package.py
    makensis installer.nsi

The generated stage directory contains the ready-to-install program tree. The installer adds shortcuts, an uninstall entry and a desktop app named AtlasPlay.exe. The in-game DLL retains the upstream filename for game compatibility. The application manages the game integration separately.
