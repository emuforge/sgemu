# sgemu-lab (the compatibility lab)

Runs games without a window and with nobody looking, to find out what they do.
What it finds is published through
[sgemu-compatibility](https://github.com/emuforge/sgemu-compatibility) and shown
on [emuforge.org](https://emuforge.org/emulators/sgemu/compatibility/). The
[harness](https://github.com/emuforge/harness) runs it:

```
./harness library sg1000 FOLDER
./harness sweep sgemu --jobs 8
./harness summary sgemu
./harness pack sgemu
```

```
cargo run --release -p sgemu-lab -- help
cargo test -p sgemu-lab
```

It is [forge](https://github.com/emuforge/forge)'s lab of stepped consoles
(`forge-sweep`), with what that needs to know of the SG-1000 and SC-3000: how a game is read and
started, the pad's buttons, what the core notes of a cartridge's board, and that Start is the pause
button. Every command is forge's. It has no `unsafe`.

## Which games

`games.tsv` has the releases that it runs. **A game is known by what is in it, and not by its file's
name:** by the SHA-1 of its data (`sgemu_core::lab::identify`). These cartridges have no header that
a dumper added, so it is the SHA-1 of the whole file. So everyone's results are about the same
releases, and nothing that the
[rules](https://github.com/emuforge/harness/blob/main/guides/rules.md#games) leave out is run or
published. It has hashes and names, and no game data. The names are as in No-Intro's sets, with an
article put first ("The Castle").

- **Games that Sega sold for the SG-1000 while it was,** and those made for Tsukuda Original's
  Othello Multivision, which runs them too.
- Not there: prototypes, betas, unlicensed and aftermarket games, the SF-7000's disks, the drawing
  tablet's program, test cartridges, and the SC-3000's own cartridges (BASIC, the Music Editor and
  learning programs), which are software for its keyboard and not games, as the owner decided. They
  run in sgemu, and were tried by hand (`docs/hw/keyboard.md`).
- A title has one line for each release. Files with the same data are one release.
- To add a release, add its line: `sgemu-lab identify FILE` says what identifies it. Check that it
  was sold at retail when it was new. A title's id and its releases never change once they are
  published.

A `.sc` file (or a `.zip` with one) runs on the SC-3000, with its 2 KB of RAM, and any other on the
SG-1000, NTSC, as the sets name them. The board is what the core's table says (`docs/status.md`).

## What a run is

Each game runs in a process of its own for 60 of the console's seconds, without saves. Nothing is
pressed until four seconds after the first picture. Then button 1 is pressed every 100 frames. In the
second half it holds right and presses 1 and 2. **The pause button is never pressed:** it is the
console's only Start, as on the app's gamepad, and a press at any time could leave a game paused, so
the lab says so to forge (`StartButton::Pause`). The same build does the same each time, however many
jobs there are, except that a run can end early when the machine is far too slow.

| Outcome | What happened |
|---|---|
| `running` | it still ran at the end. The game can still be wrong in many ways, or stay on its first screen |
| `boot-error` | it could not be started: the file is empty, or bigger than the slot |
| `crashed`, `hung` | the emulator failed |

The Z80 never stops itself, so there is no `fatal`. A game that waits for something that never comes
is `running`, even when it does nothing more.

It measures no speed. **How far a game got is a stage, and each one has its evidence:**

| Stage | What shows it |
|---|---|
| `picture` | it showed a picture. That can be wrong, or only a message |
| `responds` | **the controls change the picture.** Every five seconds, the lab goes on from the same state for one second without buttons, and with each of two. The console always does the same, so whatever differs is what the buttons did. It tries left and right first, then up and down, and then buttons 1 and 2. Only the dots that are not the same in all runs are compared, and forge decides whether that is a proof. Then the run goes on from that state, as if nothing was measured. It can be in a menu |
| `in-game` | the same **with directions**, and an agent or a person saw that it was measured in the game. The lab keeps that picture as `control.jpg` |
| `playable` | **it was run to its end by a movie, and an agent or a person saw that ending.** The lab does not play movies back yet |

What was seen is noted with `./harness vouch sgemu FILE --by agent`, before `pack`.

A folder of `--out` (`local/lab`) has a run's record and its pictures, and nothing of the file that
the game was in. `pack` writes what is to be published: the results, at most two small pictures of
each release, and `titles.json` with the titles that the database does not have yet. **Results need
no pictures.**

## What the core found, and whether it runs the same

Each run also leaves forge's `notes.json` in its folder. It is not published, and `pack` leaves it
out:

- `game`: what identifies the game, which the board table in `crates/sgemu-core/src/cartridge.rs` is
  keyed by too;
- `states`: a hash (FNV-1a, 64 bits) of the console's whole savestate after every second, of the run
  itself and not of the runs that measure the controls. Two sweeps of the same build give the same;
- `loaded` and `found`: what the core noted when the game was loaded and at the end of the run: the
  machine, the board that the table gave, and `unanswered_writes`, the writes to each 8 KB of the
  slot from $0000 that nothing on the board took. They count the runs that measure the controls too.
  A game that writes to its slot again and again has RAM on its board, which goes into the table
  with what was seen. A run with such writes is one to look at (`look`).

```
sgemu-lab notes --out DIR           # the runs with such writes: game, run, outcome, notes, name
sgemu-lab notes --out DIR --all     # every run
sgemu-lab steady GAME... --seconds 30
```

`steady` runs each game in the list twice from power on with the same buttons, and once more from a
state saved halfway that is loaded into a console that was just turned on, and compares the hash of
the state at every second, and that the loaded state saves back the same. It says the first second
that differs, and fails when one does.
