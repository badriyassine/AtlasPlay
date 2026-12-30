<div align="center">

# AtlasPlay

### In-Cab Infotainment System

A customizable infotainment system for Euro Truck Simulator 2 and American Truck Simulator, combining navigation, media playback and vehicle-specific personalization.

**Version 2.4.1.6 | Windows x64 | GPL-3.0-or-later**

</div>

---

## Overview

AtlasPlay is a Windows-based application that integrates an interactive infotainment system into supported truck dashboards in Euro Truck Simulator 2 and American Truck Simulator.

The project focuses on providing a modern driving experience through integrated navigation, multimedia services, customizable interfaces and optimized resource management.

AtlasPlay is an independent fork of [WestPlay](https://github.com/enes-less/WestPlay), introducing additional functionality, interface enhancements and performance improvements.

## Features

### Interface and Personalization

- Automatic wallpaper selection based on truck brand and model.
- Custom wallpaper importing with separate day and night variants.
- Manufacturer logo displayed during startup.
- Manual and automatic light and dark modes.
- Optional glass and transparency effects.
- Configurable fixed or auto-hiding sidebar.
- Minimalist always-on display using Windows local time.
- Native Windows settings interface.

### Multimedia

- Spotify
- YouTube Web with fullscreen controls
- Netflix Web
- Deezer
- YouTube Music
- Apple Music
- Local music playback
- Integrated Safari-style web browser

Media playback is designed to continue when switching between applications or changing the interface theme.

### Internet Radio

- 23 Moroccan radio stations.
- Native Windows audio playback.
- Automatic fallback to alternative streams where available.
- Background playback.
- Station selection and volume management.
- Persistent playback preferences.

### Audio System

- High Bass audio preset.
- Custom three-band equalizer.
- Independent bass, midrange and treble adjustments.
- Configurable media keyboard shortcuts.
- Integration with supported in-game audio controls.

### Navigation

- Two-dimensional navigation maps.
- Integration with in-game GPS data.
- Automatic map preparation.
- Vehicle position tracking.
- Simplified rendering to reduce graphical workload.

### Performance

- Reduced background CPU activity.
- Optimized wallpaper loading and memory usage.
- Optional graphical effects.
- Native desktop configuration interface.
- Removal of resource-intensive 3D map rendering.

---

## Installation

1. Navigate to the **Releases** section of this repository.
2. Download [AtlasPlay-2.4.1.5-Setup.exe](https://github.com/badriyassine/AtlasPlay-2.4.1.5-Source/releases/tag/v2.4.1.5).
3. Close Euro Truck Simulator 2 or American Truck Simulator.
4. Run the installer and complete the installation.
5. Launch AtlasPlay.
6. Select your game installation directory.
7. Click **Check game**.
8. Select **Install dashboard**.
9. Wait for the map preparation process to complete.
10. Keep AtlasPlay running and launch your game.
11. Enter a supported truck and turn on the ignition.

> **Important**
>
> If you have an existing WestPlay installation, remove its game integration before installing AtlasPlay. Running both applications simultaneously may cause compatibility issues.

## Updating

1. Close the game and AtlasPlay.
2. Download the latest installer from the Releases section.
3. Run the installer.
4. Launch AtlasPlay and check the game integration.
5. Update the dashboard integration if required.

Backing up your configuration before updating is recommended.

---

## Default Controls

| Keyboard Shortcut | Function |
|---|---|
| `Left Alt` | Interact with the dashboard |
| `Alt + 1` | Decrease volume |
| `Alt + 2` | Play or pause media |
| `Alt + 3` | Increase volume |
| `Alt + 4` | Decrease display brightness |
| `Alt + 5` | Increase display brightness |

Keyboard shortcuts and interaction preferences can be customized through Settings.

---

## Configuration

### Custom Wallpapers

AtlasPlay supports automatic wallpaper selection based on the current vehicle.

To import a custom wallpaper, navigate to **Settings > Display > Add wallpapers**.

Wallpapers can also be imported directly from the in-cab settings interface.

The following naming convention enables automatic manufacturer matching.

| Filename | Manufacturer |
|---|---|
| `Scania.jpg` | Scania |
| `Volvo.jpg` | Volvo |
| `MAN.jpg` | MAN |
| `DAF.jpg` | DAF |
| `Renault.jpg` | Renault Trucks |
| `Iveco.jpg` | Iveco |
| `Mercedes.jpg` | Mercedes-Benz |

Separate light and dark wallpaper variants can be configured using the following naming convention.

| Filename | Appearance |
|---|---|
| `Volvo.jpg` | Default |
| `Volvo.light.jpg` | Light mode |
| `Volvo.dark.jpg` | Dark mode |

Enable **Match truck brand** to automatically apply the corresponding wallpaper when switching vehicles.

### Display Preferences

| Setting | Description |
|---|---|
| Light Mode | Applies the light interface theme |
| Dark Mode | Applies the dark interface theme |
| Automatic Mode | Adjusts the appearance according to game conditions |
| Glass Theme | Enables transparency and background blur |
| Auto-hide Sidebar | Displays the sidebar during dashboard interaction |
| Always-on Display | Displays the local system time during inactivity |

### Audio Preferences

Audio settings are available under **Settings > Sound > Equalizer**.

| Preset | Description |
|---|---|
| Recommended | Default audio configuration |
| High Bass | Enhanced low-frequency response |
| Custom | Manual adjustment of individual frequency bands |

---

## Technology Stack

| Component | Technology |
|---|---|
| Application Backend | Rust |
| User Interface | React |
| Frontend Language | TypeScript |
| Desktop Framework | Tauri |
| Native Interface | Windows API |
| Browser Engine | Microsoft Edge WebView2 |
| Game Integration | SCS Telemetry SDK |
| Audio Playback | Windows Media APIs and HTML5 Audio |
| Installer | NSIS |
| Package Management | npm and Cargo |

---

## Building from Source

### Prerequisites

The following development tools are required to build AtlasPlay on Windows.

- [Node.js 24](https://nodejs.org/)
- [Rust](https://rustup.rs/) with the x64 MSVC toolchain
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)
- Desktop development with C++ workload
- Windows SDK
- Microsoft Edge WebView2 Runtime

### Build Instructions

Clone or download the repository and navigate to the project directory containing `Cargo.toml`.

Run the Windows build script.

```powershell
.\Build-AtlasPlay.cmd
```

The build script installs the required dependencies, executes automated tests, compiles the application and generates the Windows installer.

The generated installer is located in the following directory.

```text
target/release/bundle/nsis/
```

### Running Tests

Run the AtlasPlay-specific tests.

```bash
npm run test:atlas
```

Run the frontend test suite.

```bash
cd ui
npm ci
npm test
```

---

## Compatibility and Known Limitations

AtlasPlay is under active development. Compatibility may vary depending on game versions, installed modifications and system configurations.

- Some third-party trucks may require additional dashboard support.
- Radio station availability depends on external streaming servers.
- Online media services may require authentication or an active subscription.
- Protected video playback may be restricted by embedded browser limitations.
- Netflix playback may require an external browser.
- Audio equalization applies to supported playback sources.
- Game updates may require changes to the integration.
- Performance may vary depending on hardware and graphical settings.

AtlasPlay does not provide subscriptions or access to premium content.

---

## Release Notes

### Version 2.4.1.6

#### Added

- Netflix Web integration.
- Native Windows radio playback.
- High Bass equalizer preset.
- Configurable sidebar visibility.
- Local system time integration.
- Additional wallpaper selection controls.

#### Improved

- Custom wallpaper importing.
- YouTube fullscreen rendering.
- Radio playback recovery.
- Always-on display sizing.
- Background resource management.
- Wallpaper memory consumption.
- Browser session continuity.
- Settings interface stability.

#### Removed

- Mobile YouTube interface.
- Google Chrome shortcut.
- Resource-intensive 3D map rendering.

---

## Reporting Issues

Bug reports and feature requests can be submitted through the **Issues** section of this repository.

When reporting an issue, include the following information.

- AtlasPlay version
- Game name and version
- Operating system
- Processor and graphics card
- Truck manufacturer and model
- Installed modifications
- Steps required to reproduce the issue
- Relevant screenshots and application logs

Application logs are available in the following directory.

```text
Documents\AtlasPlay\logs
```

Remove any sensitive personal information before submitting log files.

---

## Contributing

Contributions are welcome.

1. Fork the repository.
2. Create a dedicated feature or bug-fix branch.
3. Implement and test your changes.
4. Commit your changes with a descriptive message.
5. Submit a pull request.

All contributions should follow the existing project structure and licensing requirements.

---

## Authors and Acknowledgements

### AtlasPlay

**Yassine Badri**

Project customization, interface development, feature integration and maintenance.

### Original Project

AtlasPlay is based on [WestPlay](https://github.com/enes-less/WestPlay), originally developed by [enes-less](https://github.com/enes-less) and its contributors.

Special thanks to the original developers for their work on the underlying architecture, game integration and dashboard functionality.

---

## Disclaimer

AtlasPlay is an independent, community-developed project.

It is not affiliated with, endorsed by or sponsored by SCS Software, vehicle manufacturers, streaming platforms or other third-party service providers.

All trademarks, product names, manufacturer logos and third-party assets remain the property of their respective owners.

Users are responsible for complying with the terms and conditions of any third-party services accessed through the application.

---

## License

AtlasPlay is distributed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**.

The original copyright notices and applicable third-party licenses are preserved.

Refer to the included `LICENSE`, `THIRD_PARTY_LICENSES.md` and `THIRD_PARTY_NOTICES.md` files for additional information.

---

<div align="center">

**AtlasPlay**

In-Cab Infotainment System for ETS2 and ATS

Enhanced and maintained by Yassine Badri

</div>
