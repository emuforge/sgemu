# sgemu

sgemu is a Sega SG-1000, SG-1000 II, and SC-3000 emulator core written in pure safe Rust, part of
[emuforge](https://emuforge.org).

These pages are built from the `docs/` folder of [the repository](https://github.com/emuforge/sgemu)
at `main`. Per-game test results live in the
[compatibility database](https://emuforge.org/emulators/sgemu/compatibility/), never in these pages.

## Ecosystem

sgemu runs standalone and across the broader [emuforge](https://emuforge.org) ecosystem:

- **[emuforge frontend](https://emuforge.org/frontend/):** one multi-system app for Linux, macOS,
  Windows, Android, and iOS that downloads verified `forge-c` cores on demand and shares battery
  saves and savestates with standalone builds.
- **[emuserver](https://emuforge.org/server/):** self-hosted server for your own game library with
  in-browser play, server streaming, cross-device save sync, and pairing with the emuforge app.
- **[wasmemu](https://emuforge.org/web/):** embeddable WebAssembly player and static packager
  serving sgemu's `stable` and `nightly` browser cores at `wasmemu.emuforge.org`.

## Using and building

- **[Using sgemu](using.md)**: running games, controls, SC-3000 physical and virtual keyboards,
  menu settings, default-built extras, and platform notes.
- **[Status](status.md)**: what console subsystems and apps are implemented, commandments
  remaining, and known gaps and guesses.
- **[Features](features.md)**: emuforge base features, SG-1000 / SC-3000 hardware coverage, and
  optional extras.
- **[Development](development.md)**: building, `tools/check.sh`, `sgemu-dev`, `sgemu-lab`, and
  external test programs.
- **[Releasing](releasing.md)**: CI workflows, published artifacts for each platform, and local
  release builds.
- **[Releases](releases.md)**: release notes for versioned releases.

## Design

- **[Architecture](architecture.md)**: crates, apps, clocks, frame loop, subsystem interactions,
  and lazy catch-up.
- **[Performance](performance.md)**: how the core stays cheap with identical output, and measured
  timings.
- **[Savestates](savestates.md)**: `forge-state` file wrapper, ordered sections and versions,
  validation, and layout tests.
- **[How it was made](how-it-was-made.md)**: owner decisions, agent work, verification methods, and
  caveats.

## Hardware and formats

- **[The hardware](hw/README.md)**: dedicated reference pages for [the Z80](hw/z80.md),
  [memory and cartridges](hw/cartridges.md), [the video chip](hw/vdp.md),
  [the sound chip](hw/psg.md), [controllers](hw/controllers.md), [the SC-3000](hw/sc-3000.md), and
  [the SC-3000's keyboard](hw/keyboard.md).

sgemu is our own implementation written from public hardware documentation and tests, licensed
under the Mozilla Public License 2.0 ([COPYING](../COPYING)). Full credits are in
[Attribution](../ATTRIBUTION.md). No game, BIOS, or other console data is included.
