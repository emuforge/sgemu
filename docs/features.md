# Features

sgemu implements the
[base](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-base) shared by
emuforge emulators alongside SG-1000, SG-1000 II, and SC-3000 hardware emulation. **State** is
*done*, *started*, *planned*, *to be surveyed*, or *not for this console* with the reason.

## The base

| Feature | State |
|---|---|
| Standalone app, `--control`, `--core`, `forge-c` C API (v0.2), libretro core, and WebAssembly core | done: standalone (`apps/sgemu`), dual-export libretro + `forge-c` (`apps/sgemu-libretro`), and zero-import Wasm (`apps/sgemu-wasm`) are published on CI releases ([Releasing](releasing.md)) |
| Open games from file picker or command line | done: `.sg`, `.sc`, or `.zip` archives |
| Shared `forge-app` menu overlay: pause, savestates, controls, settings, reset, quit | done (Reset triggers SC-3000 `RESET` `/NMI` on SC-3000, or reloads the cartridge on SG-1000) |
| Window, fullscreen, 4:3 TV aspect ratio, integer scaling, VSync, FPS display, screenshots | done |
| Audio output and volume control | done |
| Two gamepads (hot-plugged), keyboard port 1, and full SC-3000 keyboard mapping | done |
| Standard emuforge button mapping, customizable in menu | done: directions, button 1, button 2, pause/`RESET`, and SC-3000 virtual keyboard toggle ([Using sgemu](using.md#controls)) |
| Console saves (battery-backed RAM) | not for this console: no supported SG-1000 or SC-3000 board has a battery |
| Ten savestate slots per game with thumbnails, `--state` boot, and exposed system RAM (1 KiB / 2 KiB) | done: versioned `forge-state` format ([Savestates](savestates.md)) |
| Settings persisted between runs and applied live where hardware allows | done: extras apply live; Machine, Region, and Mapper apply on reset ([Using sgemu](using.md#settings)) |
| Fast forward and rewind | started: fast forward is done (`Tab`); rewind is planned once wired in `forge-app` |
| 3D picture options (render scale, antialiasing, anisotropic filtering) | not for this console: 2D TMS9918A VDP |
| Widescreen setting | not for this console: 4:3 TV output only |
| Rumble | not for this console: no controller rumbles |
| Disc speed | not for this console: cartridge console |
| CPU backend choice | not for this console: single cycle-exact Z80 implementation |
| Host performance-profile hold | not for this console: low CPU usage ([Performance](performance.md)) |

## The console's hardware

| Hardware | State |
|---|---|
| File formats: `.sg`, `.sc`, and `.zip` archives | done |
| NTSC (TMS9918A) and PAL (TMS9929A) | done |
| SG-1000 and SG-1000 II (1 KiB RAM) | done |
| SC-3000 (2 KiB RAM, port decoding, 8255 PPI) | done ([the SC-3000](hw/sc-3000.md)) |
| ROM boards up to 48 KiB | done ([memory and cartridges](hw/cartridges.md)) |
| RAM boards: The Castle (8 KiB), Taiwanese RAM A/B, Sega BASIC (32 KiB) | done: selected from our board table or Mapper override |
| Banked cartridge boards | to be surveyed: not documented in our public sources |
| Two control pads and Pause (`/NMI`) | done ([controllers](hw/controllers.md)) |
| SC-3000 keyboard matrix with ghosting and joysticks on 8255 PPI | done ([the keyboard](hw/keyboard.md)) |
| Othello Multivision keypad | planned: waiting for public port documentation |
| SC-3000 cassette and printer | planned |
| SK-1100 keyboard for SG-1000 II | planned |
| SF-7000 disk drive and Terebi Oekaki drawing tablet | to be surveyed |

## Extras

[Extras](https://github.com/emuforge/harness/blob/main/guides/commandments.md#extras) are optional
features outside the core hardware rules that plug in at the app layer (`apps/sgemu/Cargo.toml`).
All extras below are built by default and do zero extra work when set to `Standard TMS9918` / `Off`:

| Extra | Feature flag | State |
|---|---|---|
| TMS9918A palette presets (Standard TMS9918, Vibrant, Warm CRT) | `palettes` | done |
| Overscan crop: Vertical, Horizontal, Both (`forge-extra-overscan`) | `overscan` | done |
| TMS9918A per-scanline 4-sprite limit removal (composites sprites #5..#32) | `no_sprite_limit` | done |
| SC-3000 on-screen virtual keyboard overlay with configurable opacity (`forge-keypad`) | `keypad` | done |
| Custom shaders, cheats, HD texture packs | none | planned |
