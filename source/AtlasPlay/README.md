# AtlasPlay

A personal Windows dashboard for Euro Truck Simulator 2 and American Truck Simulator. This independent fork is based on [WestPlay v2.4.1](https://github.com/enes-less/WestPlay/tree/v2.4.1) by enes-less. It retains the original author credits and GPL-3.0-or-later license. Modifications are dated 30 December 2026. See [CHANGES-AtlasPlay.md](CHANGES-AtlasPlay.md) for the file list.

**Start with [START-HERE.txt](START-HERE.txt).** Open [AtlasPlay-Preview.html](AtlasPlay-Preview.html) directly from the extracted folder or use the separate self-contained preview. Neither requires Node or Rust. The in-game version needs a Windows build. No Windows installer or credentials are included.

## Windows updates

Version 2.4.1.6 adds automatic checks for [AtlasPlay releases](https://github.com/badriyassine/AtlasPlay-2.4.1.5-Source/releases). Install this first update manually. For future releases choose **Update** to download, verify, install and restart, or **Later** to postpone. The launcher also has a **Check for updates** button. Keep both games closed during installation.

To publish compatible releases follow `BUILD-WINDOWS.md` in the root of the source archive and use `Build-Release.cmd`.

## What changes in the cab

| Control | Behavior |
| --- | --- |
| Home | Seven shortcuts beside the truck name and model. All apps opens the original grid. The companion tutorial keeps its own grid. |
| Scania wallpaper | The host reports a truck change. AtlasPlay checks brand and model IDs, then chooses a matching user picture, a bundled Scania picture or the selected fallback, in that order. The Scania day and dusk pictures are original AI-generated illustrations. All Scania models share the same pair. |
| Light and Dark | The sidebar button below the clock saves a fixed theme. A fresh cab starts dark. Automatic switching is optional under Settings → Appearance. A single custom picture can stay in place as the interface changes color. |
| YouTube Web, Netflix and Deezer | Each tile opens or returns to its own tab in the in-cab WebView2 browser. AtlasPlay requests desktop layouts on the main domains and fits a nominal 1280 CSS pixels across the display. Use the page menu to zoom. The YouTube tile opens the desktop site. |
| Desktop browser | Settings → Media → Netflix on PC opens Netflix in the default Windows browser. The in-cab profile has separate cookies and history. |
| Radio | 23 Moroccan stations use Windows playback with a browser fallback. Choose a station or press Play, use Previous and Next, adjust volume or press Stop to disconnect. The selected station and volume persist. Switching to Maps keeps the radio playing. Radio participates in the game's pause, power and media-key controls. |
| Spotify | Settings → Spotify → Ad filter is off by default. When enabled, the local player hides explicitly flagged sponsored data on supported cards and mutes detected ad breaks. It restores the sound at the next track, on disable or after a timeout. It only affects this player. The ads still run, some may go undetected, and it provides no Premium features. [Spotify's guidelines](https://www.spotify.com/us/legal/user-guidelines/) prohibit blocking ads and creating or distributing ad blockers. Leave the option off to avoid using it. |

## Your pictures and stations

In the desktop companion use Settings → Display → Add wallpapers. The first imported image is applied. Turn on automatic truck matching to select photos by name. Import a picture named for a make, such as Scania.jpg, MAN.jpg or Volvo.jpg. A second file such as Volvo.dark.jpg supplies the dark version. A name matching the make overrides the built-in photo while **Match truck brand** is on. Disable that setting to always use one wallpaper. The preview selector only simulates truck changes and shows the built-in pictures.

The radio presets are in [radio.ts](ui/src/cabin/atlas/radio.ts). When editing the stations array update crates/host/src/radio-presets.json in the same order. Each preset needs a distinct id, a name, an area and a direct HTTPS stream URL. No audio is bundled. A stream can move or be unavailable by region. If a station fails, try another preset or press Play again. Sign-in, catalog, subscription, browser restrictions and protected playback are controlled by each service. The Spotify filter only affects the installed in-cab app.

## Build and check

Run **Build-AtlasPlay.cmd** from the extracted folder on Windows with Node.js 24 x64, Rust stable x64 MSVC, Visual Studio C++ tools and the Windows SDK. The build uses the npm and Cargo lockfiles and creates an unsigned NSIS installer under **target/release/bundle/nsis**. A manual Windows workflow is provided under .github/workflows/windows.yml. No release is published. The installer and some settings, internal labels and plugin filenames retain WestPlay names for compatibility. Upstream automatic updates are disabled so the fork is not replaced with a different release.

Node 24 can run the offline tests from this folder without installing dependencies.

```sh
node tools/preview.mjs --external
npm run test:atlas
node tools/preview.mjs standalone.html
```

The first command regenerates the folder preview. The last produces a standalone file with embedded pictures and icons. The offline suite uses simulated telemetry, media elements and a small DOM stand-in. It checks both themes, the two pictures, fallback, tab destinations, radio control and cleanup, and opt-in ad handling. Windows compilation, live service audio, actual layout and in-game input need testing on a compatible PC.

For a manual check, enter a Scania, switch to Light, turn the headlights on and verify that Light stays selected. Try the opposite in Dark. Change to a different make and check the fallback, then return to the Scania. Start the radio and open Maps. Start another player to check that the stream stops. Verify the WebView2 sites and the browser shortcuts separately.

## Provenance

- Upstream revision [68f83bb](https://github.com/enes-less/WestPlay/commit/68f83bb42c8338c1bac0920132ccd5b5e3d7eec7). See [README-WestPlay.md](README-WestPlay.md) for the original project and credits. Its release links refer to upstream builds.
- [LICENSE](LICENSE), [third-party notices](THIRD_PARTY_NOTICES.md), [third-party licenses](THIRD_PARTY_LICENSES.md). Keep those notices and corresponding source with redistributed builds as the licenses require.
- This is an independent customization. Vehicle and service names belong to their respective owners.
