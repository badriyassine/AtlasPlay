<h1 align="center">AtlasPlay</h1>

<p align="center">
  In-cab navigation, music and radio for Euro Truck Simulator 2 and American Truck Simulator
</p>

<p align="center">
  <strong>v2.4.1.8</strong> &nbsp;·&nbsp; Windows 10 and 11 (64-bit) &nbsp;·&nbsp; GPL-3.0-or-later
</p>

<p align="center">
  <a href="https://github.com/badriyassine/AtlasPlay/releases">Download for Windows</a>
  &nbsp;·&nbsp; <a href="#installation">Installation</a>
  &nbsp;·&nbsp; <a href="#truck-compatibility">Truck compatibility</a>
  &nbsp;·&nbsp; <a href="https://github.com/sponsors/badriyassine">Donate</a>
</p>

---

AtlasPlay puts your route, music and radio on your truck’s built-in navigation screen. Switch trucks and the dashboard can change its wallpaper to match. If your cab has no compatible GPS, you can use the AtlasPlay tablet in a supported accessory slot.

## What’s new in v2.4.1.8

- **New update source.** AtlasPlay now checks [badriyassine/AtlasPlay](https://github.com/badriyassine/AtlasPlay) for stable releases and verifies the installer before opening it.
- **Love AtlasPlay?** Choose **Donate** to visit GitHub Sponsors or **Star on GitHub** to open the project. Both buttons are in the Windows launcher and in-cab Settings. You decide whether to donate or star the project on GitHub.

> **Coming from v2.4.1.7 or earlier?** Install this version manually once from [Releases](https://github.com/badriyassine/AtlasPlay/releases). Older builds point to the retired repository. Future updates will use the new one.

## Truck displays introduced in v2.4.1.7

- **MAN TGX support.** The TGX, TGX Euro 6 and TGX 2020 now use controls sized for their displays, with larger buttons on older panels.
- **More trucks.** Setup detects the standard GPS across truck brands and checks for dedicated navigation screens, including those in UK interiors.
- **Automatic screen fitting.** When the truck model provides usable screen dimensions, AtlasPlay fits the dashboard and pointer to the visible area of the shared GPS.

If you already installed the v2.4.1.7 dashboard, you can keep it. If AtlasPlay prompts you to refresh an older integration, close the game and select **Check game files → Install dashboard**.

## Installation

You’ll need Windows 10 or 11 (64-bit), ETS2 or ATS, and the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Online services require an internet connection.

1. Close ETS2 and ATS. If you previously used WestPlay, remove its game integration first.
2. Open [Releases](https://github.com/badriyassine/AtlasPlay/releases/latest). Under **Assets**, download and run the Windows installer ending in `-Setup.exe`.
3. Open AtlasPlay and select your game. Use **Change** if you need to choose a different installation folder.
4. Select **Check game**, then **Install dashboard**. Wait for map preparation to finish.
5. Keep AtlasPlay running and start your game. Enter the cab, turn on the ignition and hold **Left Alt** to interact with the screen.

## Truck compatibility

| Cab equipment | What to expect |
| --- | --- |
| MAN TGX, TGX Euro 6 or TGX 2020 with a working GPS | AtlasPlay uses the built-in navigation screen with controls sized for the model. |
| Another truck with the standard GPS | AtlasPlay can use the shared screen, including in trucks that previously required the tablet. |
| A dedicated or modified navigation screen | Compatibility depends on the fitted interior and its GPS layout. |
| No working GPS or a decorative display | Fit the AtlasPlay tablet under **Hanging Items** or **Dashboard Sets** where available. |

Screen dimensions can vary between interiors of the same model. The new MAN layouts have passed automated tests with sample interiors. In-game verification is still pending.

## Dashboard features

| Area | Features |
| --- | --- |
| Navigation | 2D maps prepared from your installed game files and in-game GPS integration. |
| Music and video | Local music, Spotify, Deezer, Apple Music, YouTube Music, YouTube Web with fullscreen controls, and Netflix Web. |
| Radio | 23 Moroccan stations, including Radio Mars, Hit Radio and Aswat. The player tries alternate streams when available. |
| Sound | Equalizer controls and a High Bass preset for supported players. Direct Windows radio playback bypasses the equalizer. |
| Appearance | Truck branding at startup, automatic wallpapers, manual light and dark modes, optional glass effects, and a fixed or auto-hiding sidebar. |
| Web browsing | A Safari-style browser with tabs. Switching between light and dark mode keeps open pages running. |
| Idle display | After 30 seconds without activity or media, the clock shows your PC’s local time on a black background. Tap to wake the display. |

Streaming services may require a subscription or restrict playback in embedded browsers. If Netflix blocks sign-in or video, use **Settings → Media → Netflix on PC**.

### Custom wallpapers

Open **Settings → Display → Add wallpapers** on your PC. Select **Automatic** under **Truck wallpapers** to match images by model or brand. Model-specific images take priority.

| Filename | When it appears |
| --- | --- |
| `MAN.jpg` | Default wallpaper for MAN trucks |
| `man.tgx_2020.jpg` | MAN TGX 2020 in light mode |
| `man.tgx_2020.dark.jpg` | MAN TGX 2020 in dark mode |

### Default controls

| Shortcut | Action |
| --- | --- |
| Hold **Left Alt** | Interact with the dashboard |
| **Alt + 1** / **Alt + 3** | Lower / raise volume |
| **Alt + 2** | Play or pause |
| **Alt + 4** / **Alt + 5** | Lower / raise brightness |

## Updates and troubleshooting

AtlasPlay checks for releases at startup and every six hours. You can also select **Check for updates** in the launcher. Choose **Later** to continue driving, or close the game and select **Update** to download, verify and install the new version.

**Screen blank or cropped?** Check that the fitted interior has a working GPS and the ignition is on. If the launcher asks for an integration update, complete **Install dashboard** for the correct game.

If the problem continues, [open an issue](https://github.com/badriyassine/AtlasPlay/issues/new) with your game and AtlasPlay versions, truck model, interior, and a screenshot from the driver’s seat. Use **Open log** in the launcher and remove personal information before sharing relevant lines.

## Support AtlasPlay

If you enjoy the mod, please consider **[making a donation through GitHub Sponsors](https://github.com/sponsors/badriyassine)**. Your contribution helps me test more truck interiors and keep AtlasPlay working after game updates.

You can also help by [starring AtlasPlay on GitHub](https://github.com/badriyassine/AtlasPlay), reporting compatibility issues or contributing a fix.

## Credits and license

AtlasPlay is an independent fork of [WestPlay](https://github.com/enes-less/WestPlay) by [enes-less](https://github.com/enes-less). Thank you to the original developer and everyone who has contributed to the project.

AtlasPlay is available under the [GNU General Public License v3.0 or later](source/AtlasPlay/LICENSE). See the [third-party notices](source/AtlasPlay/THIRD_PARTY_NOTICES.md) and [build instructions](BUILD-WINDOWS.md).

---

<p align="center"><strong>Yassine Badri</strong> &nbsp;·&nbsp; AtlasPlay developer &nbsp;·&nbsp; Morocco</p>
