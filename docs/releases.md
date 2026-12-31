# Releases

Release notes for versioned releases of sgemu. For per-game test results and screenshots, see the
[compatibility database](https://emuforge.org/emulators/sgemu/compatibility/).

## 0.1.2

Shared `forge` runtime upgrade bringing the new standalone mini-frontend pause menu, cross-platform
savestate handling, Android performance hints, and `wasmemu` WebAssembly runtime integration.

- **Shared mini-frontend pause menu:** standalone builds on desktop and mobile now use `forge-app`'s
  in-game pause overlay with 16-language localization (matching OS locale automatically), DPI-aware
  landscape and portrait layouts, savestate slot cards with thumbnails, and mouse, keyboard,
  gamepad, and touch navigation.
- **Cross-platform savestates:** `forge-state` and `forge-app` now support section peek/skip and
  `EMUFORG` auto-unpack for seamless savestate sharing across standalone, `emuforge` frontend,
  `emuserver`, and `wasmemu`.
- **Android performance hints:** picks up `forge-app`'s Android ADPF `APerformanceHint` frame-pacing
  hints.
- **WebAssembly and `wasmemu`:** integrates `forge`'s shared `emuforge-worker.mjs` runtime, 180 ms
  audio ring-buffer latency cap, `soundRate` reporting on every audio packet, `wasmemu-ui.wasm`
  overlay support, and automatic publishing to `wasmemu.emuforge.org`'s `stable` channel.
- **Developer CLI and docs:** `sgemu-dev --help` now exits cleanly with status 0, `tools/check.sh`
  runs the `bins` verification step, `docs/releasing.md` names `--signer-repo emuforge/forge` for
  provenance verification, and documentation covers the full emuforge ecosystem (`emuforge`
  frontend, `emuserver`, and `wasmemu`).

## 0.1.1

The same emulation as 0.1.0, with the newer shared app and core interface from `forge`.

- **Smaller downloads:** the Linux programs, libraries and AppImages have no debug information. CI keeps
  it apart, for reading crash reports.
- **Every button has a default key,** also one that a gamepad does not have.
- **For front ends:** core interface 0.3. A page is told the exact shape of the picture, so a game in a
  browser looks as it does in the app.
- **The app** looks at gamepads less often while there is none, which uses less of the processor.

## 0.1.0 - Alpha baseline

**Alpha baseline release.** sgemu 0.1.0 is the first versioned baseline for Sega SG-1000,
SG-1000 II, and SC-3000 emulation in pure safe Rust (`#![forbid(unsafe_code)]` across the core and
chips), written from public hardware documentation and tests under MPL-2.0.

### Supported hardware and file formats

- **Machines:** SG-1000 / SG-1000 II (1 KiB work RAM) and SC-3000 (2 KiB work RAM, Intel 8255 PPI,
  full keyboard matrix with ghosting, and SC-3000 port decoding), in NTSC (TMS9918A, 262 lines,
  59.92 Hz) and PAL (TMS9929A, 313 lines, 50.16 Hz).
- **File formats:** `.sg` and `.sc` cartridge images, uncompressed or inside `.zip` archives.
- **CPU (`forge-z80`):** Cycle-exact Zilog Z80 (documented and undocumented instructions, MEMPTR,
  Q/SCF/CCF behavior) verified against SingleStepTests, z80test, and ZEXDOC/ZEXALL.
- **Video (`forge-tms9918`):** Dot-accurate TMS9918A / TMS9929A covering all seven display modes
  (including undocumented bitmap modes), sprites with 5th-sprite/collision flags, CPU VRAM slot
  timing, and TI voltage-derived RGB palette.
- **Audio (`forge-sn76489`):** TI SN76489AN PSG with three tone channels, periodic/white noise,
  and READY-to-`/WAIT` bus stalling (30 Z80 wait states per write).
- **Cartridges and boards:** ROM boards up to 48 KiB plus RAM-equipped boards (The Castle 8 KiB
  RAM, Taiwanese RAM A/B, and Sega BASIC 32 KiB RAM) selected automatically from our own board
  table or overridden via the Mapper setting.
- **Controllers:** Two control pads, Pause (`/NMI`) on SG-1000, `RESET` (`/NMI`) and physical
  keyboard mapping on SC-3000.

### Published platforms and packaging

Matches `.github/workflows/ci.yml` and [Releasing](releasing.md):

- **Linux (`x86_64` and `aarch64`, both glibc 2.28+ and musl/Alpine):** standalone `.AppImage` and
  `.tar.gz`, `sgemu-lab`, and dual-export libretro + `forge-c` core zips.
- **macOS (universal `arm64` + `x86_64`):** `sgemu.app` bundle and dual-export libretro + `forge-c`
  core zip.
- **iOS (`arm64`):** unsigned/ad-hoc `.ipa` for sideloading and `forge-c` / libretro core framework.
- **Windows (`x86_64`):** portable `.zip` with static MSVC CRT (`sgemu.exe` and
  `sgemu_libretro.dll`) plus standalone libretro core zip.
- **Android (`arm64`):** signed `.apk` and dual-export libretro + `forge-c` core zip.
- **WebAssembly (`wasm32`):** zero-import `sgemu.wasm` module with JS/TS bindings and native `.zip`
  / `.sg` / `.sc` loading.

### Core and app features

- Shared `forge-app` standalone overlay menu (4:3 TV aspect by default), ten savestate slots with
  thumbnails, fast forward, screenshots, customizable gamepad and keyboard bindings, `--control`
  socket, and `--core` mode.
- Versioned `forge-state` savestates (`SGCO` v1, `SGBS` v2 with v1 compatibility, `Z80 ` v1,
  `VDP ` v1, `SN76` v1) and exposed system RAM for front-end tools.
- Dual-export `apps/sgemu-libretro` library exporting both `retro_*` and `emuforge_*` (v0.2) with
  embedded icon and controller layout assets.
- Default-built optional extras (zero cost when Off / Stock): TMS9918A palette presets (Standard,
  Vibrant, Warm CRT), overscan crop, sprite limit removal (drawing sprites #5..#32), and an
  on-screen SC-3000 virtual keyboard overlay toggled with Select.
- Queued VRAM writes, span-based lazy VDP rendering, interrupt-deadline skipping, planar 8-pixel
  column decoding, and batched PSG synthesis ([Performance](performance.md)).

### Known limitations

- Banked cartridge mappers, Othello Multivision keypad, SC-3000 cassette and printer, SK-1100
  keyboard for SG-1000 II, SF-7000 disk drive, and Terebi Oekaki drawing tablet are not yet
  implemented.
- Analog PSG audio filtering is not emulated; several undocumented bus/PPI edge behaviors remain
  marked as guesses in code and [Status](status.md).
- Rewind is not yet wired in `forge-app`, and no automated CI speed benchmark gate exists yet.

### Documentation

- [Using sgemu](using.md)
- [Status](status.md)
- [Features](features.md)
- [Architecture](architecture.md)
- [Savestates](savestates.md)
- [Releasing](releasing.md)
- [Attribution](../ATTRIBUTION.md)
- [Compatibility database](https://emuforge.org/emulators/sgemu/compatibility/)

## 0.0.1

Initial pre-alpha milestone tagging `forge-c` v0.2 C API dual-export and controller layout asset
packaging in `apps/sgemu-libretro`, along with standard SG-1000 and SC-3000 core options,
default-built extras, WebAssembly core support, and multi-platform CI releases.
