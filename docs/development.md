# Development

You need the Rust toolchain that `rust-toolchain.toml` names.

```
cargo build --release
cargo test --workspace
tools/check.sh          # everything CI runs; before every push
tools/check.sh clippy   # only one of its parts: format, clippy, tests, bins, licenses or markdown
```

`tools/check.sh` also needs two tools:

```
cargo install --locked cargo-deny
cargo install --locked --git https://github.com/emuforge/forge forge-docs
```

## Playing

```
cargo build --release
target/release/sgemu GAME.zip          # a .sg or .sc file, or a .zip with one in it
target/release/sgemu --help            # the base's options, keys and modes, which are forge-app's
```

The menu's **Machine**, **Region**, and **Mapper** settings take effect at the next reset. The
same program serves as the core for a front end (`--core`).

**The libretro / `forge-c` core** (`apps/sgemu-libretro`) dual-exports both the libretro API
(`retro_*`) and emuforge's `forge-c` C ABI (`emuforge_*`). Install the libretro core and its `.info`
file into a front end's cores folder with:

```sh
cargo build --release -p sgemu -p sgemu-libretro
target/release/sgemu --install-libretro DIR
```

**The WebAssembly core** (`apps/sgemu-wasm`) builds for `wasm32-unknown-unknown`:

```sh
cargo build --release --target wasm32-unknown-unknown -p sgemu-wasm
```

For full multi-platform release packaging (Linux glibc/musl, macOS universal, iOS, Windows,
Android, and WebAssembly), see [Releasing](releasing.md).

## Without a window

`sgemu-dev` runs the core alone. It only reads games.

```
target/release/sgemu-dev run GAME.zip --frames 3000 --plays   # time, the picture's hash, the board and the writes to the slot
target/release/sgemu-dev shot GAME.zip --at 600,1800 --out g  # pictures as g-600.ppm and g-1800.ppm
```

Its options, which its usage explains:

- `--pal` and `--sc3000` choose the machine.
- `--plays` presses buttons: pause and 1 at first, then mostly right, with 1 and 2 now and then.
- `--board rom`, `ram8000:BYTES` or `basic` runs a game on another board than the table gives.
- `--type FRAME:TEXT` types on the SC-3000's keyboard from a frame on, each key held for 4 frames.
  `{NAME}` is a key by its name, and `{A+B}` two at once: `--type '300:10 PRINT 1{CR}RUN{CR}'`.

`run` also prints `unanswered`: the writes to each 8 KB of the cartridge's slot that nothing on its
board took. A game that writes there again and again has RAM on its board, which goes into the table
in `crates/sgemu-core/src/cartridge.rs` with what was seen ([memory and
cartridges](hw/cartridges.md#how-a-board-with-ram-is-found)). It ends with status 3 when the core refuses
the game.

`run` is also how the core's speed is measured ([Performance](performance.md)).

### Comparing two builds

A change for speed must not change what games do. `sgemu-dev` has what forge's
[`tools/builds.py`](https://github.com/emuforge/forge/blob/main/tools/builds.py) needs to compare a
build with the one before it, frame by frame, and to time both (the harness's
[optimize playbook](https://github.com/emuforge/harness/blob/main/guides/playbooks/optimize.md)):

- `verify --out FILE`: four hashes for each frame, of the RAM, the picture, the sound and the whole
  state.
- `core --out FILE`: one hash for each frame, of the RAM and the state.
- `reload`: loads states in the middle of a run, into a console that has run other frames, and fails
  unless what follows is the same.
- `run`: its line of JSON also has `us`, the CPU time of a frame in microseconds, and `ram`, a hash of
  the RAM at the end.

```
python3 ../forge/tools/builds.py cases /tmp/cases.json --games FOLDER --end .zip --every 1 -- --frames 3000 --plays
python3 ../forge/tools/builds.py compare OLD/sgemu-dev NEW/sgemu-dev /tmp/cases.json --out /tmp/results.jsonl
python3 ../forge/tools/builds.py reload NEW/sgemu-dev /tmp/cases.json
python3 ../forge/tools/builds.py times OLD/sgemu-dev NEW/sgemu-dev /tmp/cases.json --rounds 2
```

A list of cases names games, so it is kept outside of every repository. The SF-7000's disks in the
SG-1000 folder have no cartridge in them, and `compare` lists them as failed.

The app can run on a hidden display with Weston's headless backend. With Weston's GL renderer, the app
waited for ever on the machine where this was tried; with `--renderer=pixman` it runs, but its screenshots
are black.
So pictures for checks come from `sgemu-dev shot`.

## Test data

Some tests read data that is not in the repository, from the folder that `SEGA8_TESTS` names. Without
it, they say "Not run" and pass. The chips' own tests are in forge (`forge-z80`, `forge-tms9918`,
`forge-sn76489`); SingleStepTests' Z80 set is read from `CHIP_TESTS` there, as its README says.

## This documentation

It is the Markdown in `docs/`, and emuforge.org makes the pages. The harness says
[how it is written](https://github.com/emuforge/harness/blob/main/guides/documentation.md), and
`forge-docs check .` (part of `tools/check.sh`) checks it. Release notes live in
[Releases](releases.md) and are updated on `main` before tagging a stable release
([Releasing](releasing.md)). The code's own documentation is not published:
`cargo doc --workspace --no-deps --open` builds it.

## The lab

`sgemu-lab` runs games without a window, each in its own process, as forge's lab of stepped consoles
does (`apps/sgemu-lab/README.md` says what a run is, and which games it runs). It only reads games, and
runs only those in its `games.tsv`.

```
cargo build --release -p sgemu-lab
target/release/sgemu-lab sweep FOLDER --jobs 8 --out DIR   # each game for 60 of the console's seconds
target/release/sgemu-lab summary --out DIR                 # how far they got, failures by cause
target/release/sgemu-lab notes --out DIR                   # the cartridges that wrote to their slot
target/release/sgemu-lab steady GAME --seconds 30          # the same each time, and from a savestate?
target/release/sgemu-lab identify FILE                     # what identifies a game, for games.tsv
```

The harness runs it the same way (`./harness library sg1000 FOLDER`, then `./harness sweep sgemu`).
Every command is forge's (`forge-sweep`), and the lab says what it needs to know of the console. A
run's folder has forge's `notes.json` beside its record: the hash of the state at every second, and
what the core noted of the cartridge's board. `notes` reads them out: a game whose writes to its slot
are counted in the thousands has RAM on its board, and goes into the table in
`crates/sgemu-core/src/cartridge.rs` with what was seen. The pause button is never pressed in a run,
as a press could leave the game paused. What identifies a game is `sgemu_core::lab::identify`, the
SHA-1 of its data, which the table is keyed by too.

## Test programs

Besides SingleStepTests (above), some tests run public test programs from the folder that
`SEGA8_TESTS` names. Without it they say "Not run" and pass.

| Folder | Program | Where, version | License | Hashes |
|---|---|---|---|---|
| `zexall-sms/0.21/` | ZEXDOC and ZEXALL for the Master System (Frank Cringle's exerciser, ported by J.G. Harston, Brett K, Eric R. Quinn, Maxim and others), which print in the TMS9918's text mode where there is no Master System VDP | <https://github.com/maxim-zhao/zexall-sms>, release `v0.21` (tag `8bfcd2ca594fa95c8dd7be33da64043b706e5480`), `ZEXALL-SMS-0.21.zip`, unpacked | GPL-2.0: run only, never committed | zip SHA-256 `704e39402516fba832b923395c7579b617896e1f00d2f036696342ab4b5fde7c`; SHA-1 `zexdoc.sms` `23e895db089b03d11ea7b448e3f61c4b427279b1`, `zexall.sms` `3cdb58bfe62d5374fd8d7cd3df35c2b4f806924c` |

```
mkdir -p $SEGA8_TESTS/zexall-sms && cd $SEGA8_TESTS/zexall-sms
curl -LO https://github.com/maxim-zhao/zexall-sms/releases/download/v0.21/ZEXALL-SMS-0.21.zip
unzip ZEXALL-SMS-0.21.zip -d 0.21

SEGA8_TESTS=... cargo test --release -p sgemu-core --test zexall -- --nocapture   # 51 s on a Ryzen 9 5950X
```

`crates/sgemu-core/tests/zexall.rs` runs both on an SG-1000 to their end (74 and 88 minutes of the
console's time), from the first 48 KB of their 64 KB files, as the SG-1000's slot has no more. It
runs the Z80 on sgemu's own bus and listens to the SDSC debug console's ports ($FC and $FD) on the
way, which the programs print to as well. Every one of their 79 CRCs is the one recorded on a Master
System, and the flags after `SCF` and `CCF` are the same every time. In a debug build they would
take too long and say "Not run". Their text-mode page on the screen looks right too (looked at by
eye with `sgemu-dev shot`).

No public test cartridge with a license was found for the TMS9918 or the SN76489 alone.
