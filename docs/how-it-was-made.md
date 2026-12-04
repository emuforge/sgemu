# How it was made

AI agents wrote sgemu together with a person. It is not a port of another emulator: it was written from
public documents and tests, and from what games do. This page says how that was done, with real examples,
and what it can and cannot show. It is for people who want to do the same, or who want to check it.

The general rules are in [the harness](https://github.com/emuforge/harness/blob/main/guides/from-scratch.md).
[The credits](../ATTRIBUTION.md) name the people whose research all of this rests on. Without their documents
and measurements, none of it would have been possible.

sgemu was made together with msemu, the Master System and Game Gear emulator, by the same person and agents
in the same days. The two share the Z80 and the sound chip, so much of this page is true of both.

## What the person decided, and what agents did

| The person (an owner of emuforge) | Agents |
|---|---|
| to write it from scratch, and its license, **MPL-2.0**, before any code | the survey before that: which documents, test data and programs there are, under which licenses, and where the documents stop |
| **that the chips every Z80 console shares are crates of their own,** in forge, for the next emulator too | wrote the interfaces between the parts first, so that agents could write the chips at the same time |
| **that a cartridge's board comes from our own table,** made from what games do, and from no other emulator's list | wrote the table's first entries from what each cartridge writes |
| what is in the database: retail games only, and not the SC-3000's own cartridges, which are software for its keyboard | built the lab that makes the database's results, and tried it on a few games |
| the logo, from drawings that agents made of the console's silver case and its red and blue stripes | wrote all of the code, the tests and these pages |

The games are the person's own. They stay where they are, and are only read, in memory. Nobody compared
anything with a real console, as there was none to compare with, and nobody has played a game to its end.

## Which sources, and why

| Used | Not used |
|---|---|
| public documents about the hardware: Charles MacDonald's SC-3000H notes, SMS Power!'s pages | the source of any emulator of these consoles, or of a Z80, TMS9918 or SN76489 inside one, in any language, an FPGA's design too |
| data sheets that a chip's maker published: TI's, Zilog's, Intel's | the console maker's manuals and development kits, and documents of unstated origin that look like them |
| measurements that people published: Sean Young's, Patrik Rak's, Maxim's | ROMs and firmware of the console maker, and disassemblies of them |
| test data and test programs whose license allows it | lists of boards for each game that other emulators keep |
| what games do, seen from outside | |

- **Why no emulator's source, even under a license that would allow it?** Its rules would come without their
  reasons, and its mistakes with them. This core's license would also rest on code whose history nobody here
  knows. Facts about hardware have neither problem.
- **Facts are taken, and text, code and tables are not.** The TMS9918A's colours are an example: TI publishes
  the voltages of each colour, and `forge-tms9918` computes RGB from them with TI's own formula. A table of RGB
  values that another program uses was not copied, and two that circulate differ from each other.
- **Where the documents stop, the code says "guess".** What an address with nothing on it reads, what the bus
  holds when an interrupt is acknowledged, and what RAM holds at power on are three. Each chip's page lists its
  own, and [Status](status.md) the rest.
- **The rules are in every agent's task,** and each agent passed them on to any it started. They are also in
  `AGENTS.md`.

## How it was built

### The survey

Before any code, an agent surveyed the sources for both consoles: the documents for each chip, the test data
and programs and their licenses, the cartridge boards, the controllers, the movies on TASVideos, and the
clocks. It wrote down where the documents stop. Two examples of what it found:

- **The Z80 has test data with every bus cycle** (SingleStepTests' set, MIT) and test programs whose expected
  values were measured on a real Z80 (Patrik Rak's z80test, MIT). So the processor could be exact from the
  start.
- **No public list says which cartridge has which board.** That is why the board table is our own (below).

### Interfaces first

The person asked for the chips to be crates that know no console. So before any chip was written, the
interfaces were: who owns the clock, in which unit each chip counts time, and what each call costs.

- **One crystal drives everything** (MacDonald, section 2): the VDP counts its 10.738635 MHz directly, two
  for each dot, and the Z80 and sound chip run on a third of it. So time is in whole numbers: a Z80 cycle is 3
  of the VDP's clocks, a line 684.
- **Every access names the cycle it is in.** The chip that it reaches catches up to that cycle first, and
  then answers. That is what lets the video and sound chips run late without anything seeing it
  ([Architecture](architecture.md)).

Then three agents wrote the Z80, the video chip and the sound chip at the same time, each in its own crate,
each with the same rules. While they did, the core was written against the interfaces.

### Tests before the parts were joined

- **The Z80** passes all 1,604,000 cases of SingleStepTests' set, which compare every register, every bus
  access and the cycle of each, and all six of z80test's programs. SingleStepTests' set was made by
  translating another emulator's Z80, so it can only show that our Z80 agrees with it. z80test's values come
  from a real Z80, so where they differ, z80test decides.
- **The video chip** is drawn late, a whole span at a time. A test runs thousands of random accesses twice,
  once late and once a dot at a time, and compares every read, every picture and the saved state.
- **The sound chip** has the same kind of test for its batches of sound.

### The first pictures, and the first board

The first build ran games without a window, through `sgemu-dev`, which presses buttons and writes pictures.
One cartridge stayed black: The Castle. sgemu counts every write to the cartridge's slot that nothing on the
board takes, and The Castle made over 70,000 writes to $8000-$9FFF in its first five seconds. So its board has
8 KB of RAM there, and with that entry in the table, it ran. This is how the table grows: the lab records those
writes for every game, and an entry is added with what was seen beside it.

### What a test program found

ZEXDOC and ZEXALL for SMS, which check every Z80 instruction's result against values from a real console, run
on the SG-1000's video chip too. All 79 of their checks pass on sgemu. They are fetched at test time, as they
are under the GPL and nothing in this repository is.

### Corrections that came from the documents

- **The sound chip holds the Z80.** MacDonald's notes say that the Z80's `/WAIT` is wired to the sound chip's
  READY, which TI's data sheet says stays low for about 32 clocks after a write. So a write to the sound chip
  costs the Z80 about 30 cycles more, and sgemu counts them ([the sound chip](hw/psg.md)).
- **A PAL SG-1000 runs at 50.16 frames a second, not 49.70.** That is the Master System's figure; the PAL
  SC-3000 has the same crystal as the NTSC one, so its frame is the same length in clocks with more lines.

### The SC-3000's keyboard

An agent wrote the 8255 PPI and the keyboard's matrix from MacDonald's notes and Intel's data sheet. The notes
contradict themselves on whether a pressed key reads 0 or 1. The agent followed "pull-ups, active low", and
checked it with BASIC: with the bits the other way round, BASIC sees every key held at once. With them as
written, it takes a program typed in, lists it and runs it.

## What it can show, and what it cannot

- **It can show that each chip does what the documents and tests say,** and that a run is the same every time
  and from a savestate. Anyone can repeat each test with the commands in [Development](development.md).
- **It cannot show what the documents do not say.** Where they stop, the code says "guess", and a real console
  would settle it. Nobody here had one.
- **What games do is in the compatibility database,** with pictures as evidence, and not on this page.
