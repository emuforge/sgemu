# Using sgemu

How to run games, configure controls and settings, use the SC-3000 physical and virtual keyboards,
manage savestates, and use sgemu across supported platforms.

## Starting a game

sgemu opens Sega SG-1000, SG-1000 II, and SC-3000 cartridge images in `.sg` or `.sc` format,
either uncompressed or inside a `.zip` archive.

- **Graphical picker:** start `sgemu` with no arguments (from your desktop menu, Finder/Dock on
  macOS, or the app icon on Android/iOS) to open a file picker.
- **Command line:**

```sh
sgemu path/to/game.sg [options]
sgemu path/to/program.sc [options]
sgemu path/to/game.zip [options]
```

When **Machine** is set to `Auto`, `.sc` files (or `.zip` archives containing a `.sc` file) start
as an SC-3000, and `.sg` files start as an SG-1000.

Common command-line options (shared across `forge-app` emulators):

| Option | Effect |
|---|---|
| `--data-dir DIR` | Override the data folder (states, settings, screenshots) |
| `--fullscreen` | Start in fullscreen and save the setting |
| `--volume N` | Set output volume (`0` to `100`) for this run |
| `--state N\|FILE` | Start directly from savestate slot `0`..`9` or a `.state` file |
| `--log LEVEL` | Log verbosity: `off`, `error`, `warn`, `info` (default), `debug`, `trace` |
| `--frames N` | Exit after `N` frames (for automated runs) |
| `--screenshot-at N` | Save a screenshot at frame `N` |
| `--screenshot-dir DIR` | Directory for screenshots (default: `screenshots/` in the data folder) |
| `--control[=PATH]` | Open a local Unix control socket alongside the window |
| `--core` | Run headless-menu mode driven by JSON over stdin/stdout for a front end |
| `--install-desktop` | Install the Linux desktop entry and icon in `~/.local/share` |
| `--install-libretro DIR` | Copy the libretro core library and `.info` file into `DIR` |
| `--version`, `--help` | Print build version/commit or command-line help |

## Controls

Up to two players are supported with USB/Bluetooth gamepads (hot-plugged through `gilrs`) and the
keyboard (port 1). Every controller binding can be customized from the menu's **Controls** page and
is saved to `controls.txt`.

### Emulator hotkeys

| Key / Input | Action |
|---|---|
| `F1`, `Escape`, or gamepad Guide button | Open or close the menu (pauses the game) |
| `F2` / `F4` | Save / load state in the current slot |
| `F6` / `F7` | Previous / next savestate slot (`0` to `9`) |
| `Tab` (hold) | Fast forward |
| `F9` | SC-3000 `RESET` key (or menu **Reset game**) |
| `F11`, `Alt+Enter`, or double-click | Toggle fullscreen |
| `F12` | Save a JPEG screenshot |

**Reset game** in the menu presses the SC-3000's `RESET` key (which triggers `/NMI`) when running
as an SC-3000. The SG-1000 has no hardware reset button, so a reset restarts the loaded cartridge.

### Default controller mapping

| Gamepad (by position) | Keyboard (SG-1000) | SG-1000 / SC-3000 |
|---|---|---|
| D-pad or left stick | Arrow keys or `W A S D` | Directional pad / Joystick |
| South | `Z` | Button 1 |
| East | `X` | Button 2 |
| Start | `Enter` | Pause (SG-1000) / `RESET` (SC-3000) |
| Select | Rebindable (`keyboard`) | Toggle SC-3000 virtual keyboard overlay |

### SC-3000 physical and virtual keyboards

When running on an SC-3000, your host keyboard maps directly to the SC-3000's 64-key matrix (see
[The SC-3000's keyboard](hw/keyboard.md#the-keys-of-the-players-keyboard) for the full layout):

- Letters, digits, punctuation, `Space`, `Enter` (`CR`), `Shift`, and `Ctrl` map naturally.
- `:` is `'`, `^` is `=`, `@` is `` ` ``, the yen sign is `\`, left `Alt` is `GRAPH`, right `Alt`
  is `FUNC`.
- `Home` is `HOME CLR`, `End` is `BREAK`, `Page Up` is pi, `Page Down` is `ENG DIER'S`, and
  `Backspace` / `Delete` / `Insert` map to `INS DEL`.
- On the SC-3000, `Enter` acts as `CR` rather than Pause; use `F9` or the gamepad Start button for
  `RESET`.
- **On-screen virtual keyboard:** press **Select** on a gamepad (the `keyboard` button) to toggle
  an on-screen SC-3000 keyboard overlay navigated with the D-pad and confirmed with Button 1. Its
  opacity can be adjusted under **Controls**.

## Settings

Press `F1`, `Escape`, or the gamepad Guide button in standalone mode to open the shared
`forge-app` mini-frontend pause menu. It supports gamepad, keyboard, mouse, and touch navigation
across 16 languages (matching the OS locale automatically), with DPI-aware landscape and portrait
layouts, ten savestate slot cards with thumbnails, and categorized display, audio, core, controls,
and touch settings.

The menu contains shared `forge-app` settings (Fullscreen, Aspect, Integer Scale, VSync, Show FPS,
Volume) plus the console and post-processing settings below (defined in `apps/sgemu/src/lib.rs`).
Because the SG-1000 and SC-3000 output to a television, the default aspect ratio is 4:3.

### Hardware settings

| Setting | Values (default first) | Applies |
|---|---|---|
| Machine | Auto, SG-1000, SC-3000 | On reset |
| Region | NTSC, PAL | On reset |
| Mapper | Auto, SG-1000, The Castle (8 KB), Taiwanese RAM A, Taiwanese RAM B, Sega BASIC | On reset |

### Default-built extras

These optional extras are built into the standard app and core (`apps/sgemu/Cargo.toml`) and do no
extra work when set to `Standard TMS9918` / `Off`:

| Setting | Values (default first) | Applies | Scope |
|---|---|---|---|
| Palette | Standard TMS9918, Vibrant, Warm CRT | Immediately | All |
| Overscan | Off, Vertical, Horizontal, Both | Immediately | All |
| Remove sprite limit | Off, On | Immediately | All |
| SC-3000 keyboard opacity | `100%`, `75%`, `50%`, `25%` | Immediately | SC-3000 only (in Controls) |

## Data directory and savestates

Default location: `$XDG_DATA_HOME/sgemu` (or `~/.local/share/sgemu`) on Linux, standard app data
paths on macOS/Windows, and app-private storage on Android/iOS.

| Path | Contents |
|---|---|
| `settings.txt`, `controls.txt` | Saved menu settings and controller bindings (`name = value`) |
| `screenshots/` | Screenshots captured with `F12` |
| `states/<game id>/` | Ten savestate slots (`slotN.state` and `slotN.bmp` thumbnails) |

No supported SG-1000 or SC-3000 cartridge board has battery-backed RAM, so sgemu writes no `.sav`
files. See [Savestates](savestates.md) for the exact savestate format and compatibility rules.

## Platform notes and the emuforge ecosystem

- **Linux (x86-64 and arm64, glibc and musl):** Published as `.AppImage` and `.tar.gz` archives
  plus standalone libretro/C core zips. Wayland, X11, and audio backends are loaded at run time.
- **macOS (universal arm64 + x86-64):** Unpack `sgemu.app` from the `.zip`. Pre-releases are
  ad-hoc signed; allow the app once in System Settings > Privacy & Security or remove the
  quarantine attribute (`xattr -dr com.apple.quarantine /Applications/sgemu.app`).
- **Windows (x86-64):** Portable `.zip` with static MSVC CRT (`sgemu.exe` and `sgemu_libretro.dll`).
- **Android (arm64):** Install the `.apk`. Picked files are opened through Android's document
  provider.
- **iOS (arm64):** Published as an unsigned/ad-hoc `.ipa` for sideloading and an iOS core
  framework archive (`-arm64-ios-core.zip`).
- **WebAssembly (`wasm32`) and [wasmemu](https://emuforge.org/web/):** Zero-import `sgemu.wasm`
  module paired with `forge`'s shared `emuforge-worker.mjs` runtime and `wasmemu-ui.wasm`
  in-game overlay. Published automatically to the `stable` and `nightly` channels at
  `wasmemu.emuforge.org` for embedding with `<emuforge-player>` or bundling with `wasmemu-pack`.
- **[emuforge frontend](https://emuforge.org/frontend/):** Multi-system desktop and mobile app
  that fetches sgemu's SHA-256-verified `forge-c` core on demand and shares savestates with
  standalone builds.
- **[emuserver](https://emuforge.org/server/):** Self-hosted library server that plays your games
  in any browser via WebAssembly or streams them from the server, pairs with the emuforge app for
  native playback, and syncs savestates across devices.
- **Libretro and `forge-c` front ends:** `apps/sgemu-libretro` dual-exports both the libretro API
  (`retro_*`) and emuforge's native `forge-c` C ABI (`emuforge_*`) with embedded icon and
  controller layout assets. Use the platform `-libretro.zip` archive or run
  `sgemu --install-libretro DIR`.
