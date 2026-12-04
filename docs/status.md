# Status

What works today, and what does not. `ROADMAP.md` says what comes next. What games do on sgemu is in
[its compatibility database](https://emuforge.org/emulators/sgemu/compatibility/), and not here.

## The console

| Part | State |
|---|---|
| Z80 | All instructions, documented and not, exact to each bus cycle. It passes all 1,604,000 cases of SingleStepTests, all six programs of z80test, and ZEXDOC and ZEXALL on the SG-1000 ([the Z80](hw/z80.md)) |
| Video chip | The TMS9918A and the TMS9929A: all seven modes, the undocumented ones too, sprites with their limits and flags, the CPU's slots, and the colours from TI's voltages, drawn to the dot. No test program for the chip alone was found, so its tests are made from the documents ([the video chip](hw/vdp.md)) |
| Sound chip | TI's SN76489AN: three tones, both kinds of noise, volume, and READY on the Z80's `/WAIT`, which costs 30 T-states a write. The analogue side is not there ([the sound chip](hw/psg.md)) |
| Memory and cartridges | The SG-1000's 1 KB and the SC-3000's 2 KB of RAM, ROM up to 48 KB, and RAM on the board from our own table. No board with banks ([memory and cartridges](hw/cartridges.md)) |
| Controllers | Two pads and the pause button on `/NMI` ([controllers](hw/controllers.md)) |
| SC-3000 | Its port decoding, its 8255 PPI, the keyboard's matrix with ghosting, the joysticks and the RESET key ([the SC-3000](hw/sc-3000.md), [the keyboard](hw/keyboard.md)). No cassette or printer |
| Regions | NTSC (TMS9918A, 262 lines) and PAL (TMS9929A, 313 lines) |
| No BIOS | The SG-1000 and SC-3000 have none: the Z80 starts in the cartridge |
| Savestates | All of the console, in forge's `forge-state`, with a version for each section |

## The app

The app is forge's `forge-app` with sgemu's core: a window, sound, gamepads, the menu, savestates, fast
forward, screenshots and button mapping are forge's ([cores and front ends](https://github.com/emuforge/harness/blob/main/guides/frontends.md)).
It reads `.sg` and `.sc` files, and `.zip` files with one in them. Its two settings, **Machine** (Auto, SG-1000
or SC-3000) and **Region** (NTSC or PAL), take effect at the next reset, as they are which console it is.
Auto is the SC-3000 for a `.sc` file, or a `.zip` with one in it, and the SG-1000 for any other. On the
SC-3000, the player's keyboard is its keyboard ([the keyboard](hw/keyboard.md#the-keys-of-the-players-keyboard)).

- **The app has not been tested as a player sees it** ([how](https://github.com/emuforge/harness/blob/main/guides/playbooks/test-app.md)).
- `apps/sgemu-libretro` is the libretro core, from forge's adapter. It has not been tried in a libretro front
  end.

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1, 2 | the C API is not built for sgemu. `--core` and the libretro core are forge's, and have not been tried with sgemu |
| 4 | button mapping is forge-app's, and has not been tried with a gamepad by a person |
| 5 | rewind, which forge does not have yet |
| 6 | a test records the PPI's part of a savestate, and not the whole layout of the sections `SGCO` and `SGBS` |
| 7 | determinism is by design, and the lab's `steady` check compares runs of a person's games, and runs from a savestate. It is not yet a test that every check runs |
| 8 | no speed standard yet, and the app is not measured in use, from the core to the screen ([performance](performance.md)) |
| 9 | the lab is there, and no results are published yet. The app has not been tested as a player sees it, and no binary has been published |

## Known gaps and guesses

Each is marked "guess" in the code, with what it rests on.

- **Boards:** the table has the boards that were found so far. The RAM adapters that were sold in Taiwan are
  not documented in what we read, and no board with banks is there. The sizes of some boards' RAM are guesses
  ([the table](hw/cartridges.md#the-table)).
- **The Othello Multivision:** its keypad and ports are not documented in what we read. sgemu runs its
  games as SG-1000 cartridges, with the pads.
- **The SC-3000:** no cassette, printer, SK-1100 or SF-7000. The open bus reads $FF, where the console gives
  the byte of the Z80's last refresh cycle. Where the PPI and the video chip both answer, their bytes are
  ANDed. Port C's row while the PPI is not set up, port B's `/CONT`, and paths of more than one ghost step in
  the matrix are guesses ([the SC-3000](hw/sc-3000.md), [the keyboard](hw/keyboard.md)).
- **The console:** RAM at power on (0), what an address with nothing on it reads on the SG-1000 (the high
  byte of the address, as on the SC-3000), what the bus holds in an interrupt acknowledge ($FF), the odd pad
  port's bits 4 to 7 (1), and that the pause button and the RESET key make an NMI when pressed and none when
  let go.
- **The sound chip:** that READY goes low with `/IORQ` and always for 32 clocks, and the chip's own guesses
  ([the sound chip](hw/psg.md#gaps-and-guesses)).
- **The video chip** and **the Z80** list theirs on their pages ([video](hw/vdp.md#gaps-and-guesses),
  [Z80](hw/z80.md#what-is-a-guess-and-where-the-sources-disagree)).
