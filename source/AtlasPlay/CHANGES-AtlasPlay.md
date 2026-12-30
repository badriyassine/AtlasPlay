# AtlasPlay modifications · 30 December 2026

All files listed here were changed or added for the independent AtlasPlay fork of WestPlay 2.4.1 (68f83bb42c8338c1bac0920132ccd5b5e3d7eec7). This edition retains the GPL-3.0-or-later license and original notices. The original README is preserved as README-WestPlay.md.

This fork adds a truck-aware launcher, two original Scania pictures, a persistent manual theme switch, full YouTube and Deezer browser pages, desktop account shortcuts, radio, and an optional Spotify filter. The branded companion has a separate app ID and no upstream update checks. The build tools, preview and tests are included with the source.

## Project links and updates · 2.4.1.8

The launcher now checks releases from [badriyassine/AtlasPlay](https://github.com/badriyassine/AtlasPlay) using the new repository ID and the existing publisher ID. Older versions need a one-time manual installation. The launcher, in-cab Settings and companion support page link to the project's GitHub Sponsors and repository pages. Both actions open the PC browser. The 2.4.1.7 game plugin remains compatible.

Changes cover the update catalog, native launcher, host project links, cabin Settings, companion support pages, translations, preview, tests, release documentation and packaging.

## In-dash truck screens · 2.4.1.7

The standard GPS overlay now works by screen type across truck makes. MAN TGX, TGX Euro 6 and TGX 2020 have model-specific control sizes. Setup reads vehicle definitions and follows interior includes to locate dedicated GPS screens. It skips unrecognized scripts and preserves the existing coach, accessory and reversing camera behavior. For shared navigation screens, setup stores a screen rectangle from an available cab model when it can identify the GPS material. The cabin uses that rectangle for the page and pointer. The launcher prompts existing users to refresh their dashboard integration.

Changed files include atlas-version.txt, app/src/setup.rs, app/src/setup/launcher.rs, crates/shared/screen_layouts.txt, crates/shared/src/lib.rs, crates/setup/src/trucks.rs, crates/setup/src/game_mod.rs and its truck_gps and gps_fit modules, crates/host/src/lib.rs, the cabin screen profiles and tests, and the installation notes.

## Native updates · 2.4.1.6

The Windows launcher checks the AtlasPlay GitHub repository in the background, presents an Update or Later choice, and displays download progress. The updater validates repository, publisher, release and installer details before handing over to setup. The new installer waits for AtlasPlay to exit before replacing files and restarting. It keeps existing settings and map data. The old upstream updater plug-in and endpoint were removed.

Changes cover atlas-version.txt, Cargo.lock, app/Cargo.toml, app/tauri.conf.json, app/native/window.c, app/src/main.rs, app/src/setup/launcher.rs, app/src/update.rs and its catalog and network modules, crates/setup/src/game.rs, crates/host/src/log.rs, the installer, packaging scripts and documentation.

## Media, photos and performance · 2.4.1.5

The Windows picker runs on the launcher thread and applies the imported wallpaper. The cab loads only the displayed wallpaper and its outgoing transition. The smaller clock uses Windows local time. New settings include High bass and a fixed or auto-hiding sidebar. The host reduces polling during inactivity. Radio uses a Windows player with browser fallback. The browser uses a full-viewport YouTube player. Netflix opens its official site in a separate tab. The Chrome shortcut and mobile YouTube tile have been retired.

Changes include app/native/window.c, app/src/setup/launcher.rs, crates/setup/src/pick.rs, crates/host/Cargo.toml, the host radio, messaging, browser and settings modules, cabin media, display, navigation and localization, icons, tests, preview and the installer.

## Native settings and 2D navigation · 2.4.1.4

The Windows Settings panel runs on the launcher thread and uses native controls. The dashboard also has new quick settings. Both expose glass effects and the idle clock. The browser keeps tabs alive on theme changes, expands YouTube video in the cabin and includes a separate desktop Chrome shortcut. Radio now has 23 presets with bounded reconnect and alternate sources where available. This release skips 3D building and elevated road exports and displays old map caches in 2D. The existing game bridge and plugin remain compatible.

The changes affect app/native/window.c, app/src/{desktop,main,customize,setup/launcher}.rs, crates/host/src/{settings,lib,log,safari}.rs, safari.js, crates/mapdata/src/{export,surface/mod}.rs, ui/src/shared/host.ts, the cabin settings, startup, browser, maps, radio and wallpaper components, UI tests, preview and installer. The 48 additional vehicle illustrations were generated for AtlasPlay and are visual approximations. Unrecognized models fall back to their make or the selected wallpaper. Brand images are for identifying vehicles only. See THIRD_PARTY_NOTICES.md.

## Native launcher · 2.4.1.3

This release replaces the desktop onboarding page and Basic setup dialog with a native Win32 launcher. It includes live map progress, game selection, background checks and installation, plugin updates and removal. The optional settings window and truck screen still use WebView2. The in-game plugin retains its compatible filename and bridge protocol. Existing map data and settings use the same app ID. New game assets and logs use Documents/AtlasPlay after updating the dashboard.

Changes include app/native/window.c, app/src/setup/launcher.rs, app/src/desktop.rs, app/src/main.rs, app/src/setup.rs, the app build and packaging files, the companion pages, UI translation files and branding strings in the Rust crates. The original project credits and license notices are retained.

## Modified upstream files
 
- `app/icons/icon.ico` and the associated app PNG sizes now use the existing navy and gold AtlasPlay mark for Windows.

- `.gitattributes`
- `README.md`
- `app/src/main.rs`
- `app/src/update.rs`
- `app/tauri.conf.json`
- `app/tauri.release.conf.json`
- `crates/host/src/customize.rs`
- `crates/host/src/safari.rs`
- `crates/host/src/spotify.js`
- `crates/host/src/spotify.rs`
- `package.json`
- `ui/cabin.html`
- `ui/index.html`
- `ui/src/cabin/CabinApp.tsx`
- `ui/src/cabin/apps/AppScreen.tsx`
- `ui/src/cabin/apps/safari/WebPage.tsx`
- `ui/src/cabin/apps/settings/SettingsApp.tsx`
- `ui/src/cabin/apps/spotify/spotify.ts`
- `ui/src/cabin/boot/BootScreen.tsx`
- `ui/src/cabin/dashboard/nowPlaying.test.ts`
- `ui/src/cabin/dashboard/nowPlaying.ts`
- `ui/src/cabin/dashboard/useNowPlaying.ts`
- `ui/src/cabin/dashboard/widgets.tsx`
- `ui/src/cabin/shell/Sidebar.tsx`
- `ui/src/cabin/state/apps.test.ts`
- `ui/src/cabin/state/apps.ts`
- `ui/src/cabin/state/connectHost.test.ts`
- `ui/src/cabin/state/hooks.ts`
- `ui/src/cabin/state/looks.ts`
- `ui/src/cabin/state/navigation.test.ts`
- `ui/src/cabin/state/navigation.ts`
- `ui/src/cabin/state/store.test.ts`
- `ui/src/cabin/state/store.ts`
- `ui/src/cabin/state/strings/bg_bg.ts`
- `ui/src/cabin/state/strings/ca_es.ts`
- `ui/src/cabin/state/strings/cs_cz.ts`
- `ui/src/cabin/state/strings/da_dk.ts`
- `ui/src/cabin/state/strings/de_de.ts`
- `ui/src/cabin/state/strings/el_gr.ts`
- `ui/src/cabin/state/strings/en_gb.ts`
- `ui/src/cabin/state/strings/en_us.ts`
- `ui/src/cabin/state/strings/es_es.ts`
- `ui/src/cabin/state/strings/et_ee.ts`
- `ui/src/cabin/state/strings/eu_es.ts`
- `ui/src/cabin/state/strings/fi_fi.ts`
- `ui/src/cabin/state/strings/fr_fr.ts`
- `ui/src/cabin/state/strings/gl_es.ts`
- `ui/src/cabin/state/strings/hr_hr.ts`
- `ui/src/cabin/state/strings/hu_hu.ts`
- `ui/src/cabin/state/strings/it_it.ts`
- `ui/src/cabin/state/strings/ja_jp.ts`
- `ui/src/cabin/state/strings/ka_ge.ts`
- `ui/src/cabin/state/strings/ko_kr.ts`
- `ui/src/cabin/state/strings/lt_lt.ts`
- `ui/src/cabin/state/strings/lv_lv.ts`
- `ui/src/cabin/state/strings/mk_mk.ts`
- `ui/src/cabin/state/strings/nl_nl.ts`
- `ui/src/cabin/state/strings/no_no.ts`
- `ui/src/cabin/state/strings/pl_pl.ts`
- `ui/src/cabin/state/strings/pt_br.ts`
- `ui/src/cabin/state/strings/pt_pt.ts`
- `ui/src/cabin/state/strings/ro_ro.ts`
- `ui/src/cabin/state/strings/ru_ru.ts`
- `ui/src/cabin/state/strings/sk_sk.ts`
- `ui/src/cabin/state/strings/sl_sl.ts`
- `ui/src/cabin/state/strings/sr_sp.ts`
- `ui/src/cabin/state/strings/sr_sr.ts`
- `ui/src/cabin/state/strings/sv_se.ts`
- `ui/src/cabin/state/strings/tr_tr.ts`
- `ui/src/cabin/state/strings/uk_uk.ts`
- `ui/src/cabin/state/strings/vi_vn.ts`
- `ui/src/cabin/state/strings/zh_cn.ts`
- `ui/src/cabin/state/strings/zh_tw.ts`
- `ui/src/cabin/wallpapers.ts`
- `ui/src/companion/Companion.tsx`
- `ui/src/companion/pages/Accounts.tsx`
- `ui/src/companion/preview.ts`
- `ui/src/companion/useHostStatus.ts`
- `ui/src/shared/host.ts`
- `ui/src/shared/icons.test.ts`
- `ui/src/shared/icons.ts`
- `ui/src/shared/media.ts`
- `ui/src/spotifyPage.test.ts`

## Added files

- `.github/workflows/windows.yml`
- `AtlasPlay-Preview.html`
- `Build-AtlasPlay.cmd`
- `CHANGES-AtlasPlay.md`
- `README-WestPlay.md`
- `START-HERE.txt`
- `tools/atlas.test.mjs`
- `tools/preview.mjs`
- `tools/preview.template.html`
- `tools/preview.test.mjs`
- `ui/public/icons/atlas-grid.svg`
- `ui/public/icons/atlas.svg`
- `ui/public/icons/westplay/deezer.dark.svg`
- `ui/public/icons/westplay/deezer.light.svg`
- `ui/public/icons/westplay/radio.dark.svg`
- `ui/public/icons/westplay/radio.light.svg`
- `ui/public/wallpapers/scania.dark.png`
- `ui/public/wallpapers/scania.png`
- `ui/src/cabin/atlas/Atlas.tsx`
- `ui/src/cabin/atlas/WebApp.tsx`
- `ui/src/cabin/atlas/atlas.css`
- `ui/src/cabin/atlas/panels.ts`
- `ui/src/cabin/atlas/radio.ts`
- `ui/src/cabin/atlas/services.ts`
- `ui/src/cabin/atlas/truck.ts`
