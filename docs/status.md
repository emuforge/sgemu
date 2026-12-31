# Status

What works today, and what does not, by part of the console and by app. [Roadmap](../ROADMAP.md)
says what comes next. What individual games do belongs in the
[compatibility database](https://emuforge.org/emulators/sgemu/compatibility/), never here.

## The console

| Part | State |
|---|---|
| Z80 | forge's `forge-z80`: all instructions (documented and undocumented), exact to each bus cycle. Passes SingleStepTests, all six programs of z80test, and ZEXDOC/ZEXALL on the SG-1000 ([the Z80](hw/z80.md)) |
| Video chip | forge's `forge-tms9918`: TMS9918A and TMS9929A, all seven display modes including undocumented bitmap modes, sprites with limits and flags, CPU VRAM slots, and TI voltage-derived RGB palette, drawn lazily to the dot ([the video chip](hw/vdp.md)) |
| Sound chip | forge's `forge-sn76489`: TI SN76489AN, three tone channels, periodic and white noise, volume, and READY on the Z80's `/WAIT` (30 T-states per write). Analog filtering is not emulated ([the sound chip](hw/psg.md)) |
| Memory and cartridges | SG-1000 1 KiB RAM, SC-3000 2 KiB RAM, ROM up to 48 KiB, RAM boards (The Castle 8 KiB, Taiwanese RAM A/B, Sega BASIC 32 KiB) via board table or manual Mapper override. No banked mappers ([memory and cartridges](hw/cartridges.md)) |
| Controllers | Two pads and Pause on `/NMI` ([controllers](hw/controllers.md)) |
| SC-3000 | Port decoding, 8255 PPI, keyboard matrix with ghosting, joysticks, `RESET` key on `/NMI`, host keyboard mapping, and on-screen virtual keyboard overlay ([the SC-3000](hw/sc-3000.md), [the keyboard](hw/keyboard.md)). No cassette or printer |
| Regions | NTSC (TMS9918A, 262 lines, 59.92 Hz) and PAL (TMS9929A, 313 lines, 50.16 Hz) |
| Boot | The SG-1000 and SC-3000 have no BIOS: the Z80 starts directly at `$0000` in the cartridge |
| Savestates | Full machine state via `forge-state` (`SGCO` v1, `SGBS` v2 with v1 compatibility, `Z80 ` v1, `VDP ` v1, `SN76` v1; [Savestates](savestates.md)) |

## The app

| App | Crate | State |
|---|---|---|
| Standalone app | `apps/sgemu` | Implemented on `forge-app`: Linux (x86-64/arm64, glibc/musl), macOS (universal), iOS (arm64), Windows (x86-64), Android (arm64); overlay menu (4:3 TV default), 2 players, SC-3000 keyboard + virtual keypad, 10 savestate slots, `--control`, `--core`, and default-built extras ([Using sgemu](using.md)) |
| Libretro and `forge-c` core | `apps/sgemu-libretro` | Implemented: single `cdylib` dual-exporting libretro (`retro_*`) and emuforge `forge-c` C ABI (`emuforge_*`) with embedded icon, controller layout/SVG assets, and game identification |
| WebAssembly core | `apps/sgemu-wasm` | Implemented on `forge-wasm`: zero-import `wasm32` module with JS/TS bindings and native `.zip` / `.sg` / `.sc` loading |
| Developer CLI | `apps/sgemu-dev` | Implemented: headless `run`, `shot`, `verify`, `core`, and `reload` commands with `--board` and `--type` scripting |
| Compatibility lab | `apps/sgemu-lab` | Implemented on `forge-sweep`: unattended sweeps, playtesting sessions (`play`), board-write notes (`notes`), determinism/savestate checks (`steady`), and result packing |

## Commandments not kept yet

Against [emuforge's ten commandments](https://github.com/emuforge/harness/blob/main/guides/commandments.md):

| | Missing |
|---|---|
| 2. One binary | Standalone binaries and `apps/sgemu-libretro` dynamic libraries are packaged separately by forge's release scripts rather than as one single-file binary on every platform |
| 4. Controls | Full human gamepad playtest across SG-1000 and SC-3000 virtual keyboard controls is still ongoing |
| 5. The base | Rewind is not wired in `forge-app` yet |
| 7. Determinism | Determinism is verified by design and `sgemu-lab steady`, not yet as an automated CI gate |
| 8. A standard build and speed | No automated CI speed benchmark gate yet; whole-app timings with sound and on modest hardware have not been measured ([Performance](performance.md)) |
| 9. Tested in every mode | CI has no commercial game ROMs, so end-to-end game tests, `--core`, libretro, and `SEGA8_TESTS` suites run locally rather than in CI |

## Known gaps and guesses

Each guess is marked "guess" in the code with its source or rationale:

- **Boards:** the board table contains boards discovered so far (and manual overrides cover SG-1000,
  The Castle 8 KiB, Taiwanese RAM A/B, and Sega BASIC). Banked cartridge boards are not documented
  in our public sources, and some board RAM sizes are guesses ([the table](hw/cartridges.md#the-table)).
- **Othello Multivision:** its keypad and ports are not documented in our sources; sgemu runs its
  cartridges as SG-1000 cartridges with pads.
- **SC-3000:** no cassette, printer, SK-1100 keyboard add-on, or SF-7000 disk drive. Open bus reads
  `$FF` rather than the Z80's last refresh byte. Where both PPI and VDP answer, their bytes are
  ANDed. Port C's row before PPI setup, port B's `/CONT`, and multi-step matrix ghosting paths are
  guesses ([the SC-3000](hw/sc-3000.md), [the keyboard](hw/keyboard.md)).
- **Console details:** RAM fill at power-on (`0`), open-bus reads on SG-1000 (high address byte,
  as on SC-3000), interrupt acknowledge bus byte (`$FF`), odd pad port upper bits (`1`), and
  falling-edge-only `/NMI` on Pause / `RESET` are guesses.
- **Sound chip:** READY going low with `/IORQ` for 32 clocks every write and chip-level details
  ([the sound chip](hw/psg.md#gaps-and-guesses)).
- **Video chip and Z80:** each lists its own documented gaps and guesses ([video](hw/vdp.md#gaps-and-guesses),
  [Z80](hw/z80.md#what-is-a-guess-and-where-the-sources-disagree)).
