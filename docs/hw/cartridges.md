# Memory and cartridges

The SG-1000's Z80 sees 64 KB of memory. The cartridge has the first 48 KB, and the console's own RAM the
last 16 KB. There is nothing else: **the SG-1000 and the SC-3000 have no BIOS or boot ROM.** At power on the
Z80 starts at $0000, which is the cartridge's first byte, so sgemu needs no file but the game.

A cartridge does not say what is on its board. Most have only ROM. Some have RAM too, and sgemu knows them
from **our own table of boards**, made from what each cartridge does in our lab. The code is
`crates/sgemu-core/src/cartridge.rs` and, for what the Z80 sees, `bus.rs`.

## Where the facts are from

- **Charles MacDonald, "Sega SC-3000H hardware notes"** (2004, on SMS Power!), section 2 (the SC-3000's 2 KB
  of RAM) and section 3 (the memory map, which is "mostly defined by the cartridge", the cartridge's pin B03
  that turns the console's RAM off, the boards that he opened, and what an address with nothing on it reads).
- **SMS Power!'s "Memory Map" page** for the SG-1000's 1 KB of RAM.
- **What cartridges do, seen from outside:** which addresses each one writes to, counted by sgemu (below).

No other emulator's list of boards was used, nor its code.

## The memory map

| Addresses | What answers | Source |
|---|---|---|
| $0000–$BFFF | the cartridge's slot: its ROM, and RAM if its board has some | MacDonald, section 3 |
| $C000–$FFFF | the console's RAM: 1 KB on the SG-1000, seen 16 times, and 2 KB on the SC-3000, seen 8 times | SMS Power!'s "Memory Map"; MacDonald, section 2 |

- **A cartridge can take all of it.** With pin B03, a board turns the console's RAM off and answers from
  $C000 to $FFFF itself (MacDonald, section 3). sgemu's `Basic` board does this (below).
- **An address where nothing answers** reads the high byte of its address, as MacDonald saw on his SC-3000H.
  That the SG-1000 does the same is taken from that. A write there goes nowhere.
- **The RAM at power on** holds 0 in every byte. No document says what it holds (guess). `Settings::ram_fill`
  can give it another value, for tests.

The ports are a second space of 256 addresses, which the [controllers](controllers.md), the
[video chip](vdp.md), the [sound chip](psg.md) and, on the SC-3000, its [PPI](sc-3000.md) answer.

## The boards

| Board | ROM | RAM | Source |
|---|---|---|---|
| `Rom` | up to 48 KB, from $0000 | none | MacDonald, section 3 |
| `RamAt8000 { size }` | up to 32 KB, from $0000 | `size` bytes from $8000 to $BFFF, seen again every `size` bytes | MacDonald, section 3: such a socket has 2 KB on Safari Hunting's board, and 16 KB on BASIC Level III A's |
| `Basic` | up to 32 KB, from $0000 | 32 KB from $8000 to $FFFF, with the console's RAM off | MacDonald, section 3: BASIC Level III with all four of its RAM chips |

- **A ROM that is smaller than its window is seen again above itself,** at every power of two. MacDonald found
  Safari Hunting's 16 KB at $0000 and again at $4000; that every smaller ROM does so is a guess from that one
  board. A ROM whose size is not a power of two is seen again at the next power of two, and the addresses past
  its end that are not seen again read as nothing answers.
- **A file of more than 48 KB** (or of more than 32 KB on a board with RAM) **is refused**, as is an empty
  file. No board with banks is there.
- **ROM takes no writes.** A write to the slot that nothing on the board takes is counted (below).
- The board's RAM is in savestates. None of these boards has a battery, so there are no saves of the game's
  own.

## The table

**Which board a cartridge has comes from our table,** by the SHA-1 of its data (`BOARDS` in `cartridge.rs`).
The SHA-1 is of the whole file: these cartridges have no header that a dumper added. A cartridge that is not
in the table is `Rom`. Each entry has a comment with what was seen: how many writes went to which addresses,
and which sizes of RAM were tried.

| Cartridge | Board | What the size rests on |
|---|---|---|
| The Castle (Japan) | 8 KB at $8000 | the window that it writes to |
| BASIC Level III (Europe, Australia, New Zealand) | 16 KB at $8000 | MacDonald's PAL BASIC Level III A (section 3) |
| BASIC Level III (Japan) | 16 KB at $8000 | as the one above (guess: its board is not in what we read) |
| BASIC Level II (Japan) | 2 KB at $8000 | all that it uses (guess for the board) |
| Home BASIC (Japan) | 16 KB at $8000 | the window that it writes to. Whether its board has more, with the console's RAM off, is not known (guess: no) |
| Electronic Salesman (Japan) (Proto) | 8 KB at $8000 | the window that it writes to |
| Music Editor (Europe, Australia, New Zealand) and (Japan) | 8 KB at $8000 | the window that it writes to (guess: how much it uses for music is not known) |

All but The Castle are programs for the [SC-3000](sc-3000.md), and are run on that machine. No entry has
`Basic`, which is there for trying.

## How a board with RAM is found

**A game that writes to its slot again and again has RAM there.** ROM takes no writes, so a cartridge that
writes thousands of times to one window is using RAM in it. So sgemu counts the writes to the slot that nothing on the
board took, for each 8 KB from $0000 (`Cartridge::unanswered_writes`). The count is not state, and changes
nothing that the game sees.

Step by step, for a write of $3C to $8123 by a cartridge on a `Rom` board:

1. The Z80 writes, and the bus is told the address and the cycle (`forge_z80::Bus::write`).
2. The address is below $C000, so it is the cartridge's.
3. The board is `Rom`, which takes no writes, so the count of the 8 KB from $8000 (the fifth, $8123 >> 13 =
   4) goes up by one. Memory is unchanged, and a read of $8123 gives the ROM's byte, as on a console.
4. On a `RamAt8000 { size: 0x2000 }` board, the same write goes into the board's RAM at $8123 % $2000 = $0123,
   and the next read of $8123, or of $A123, gives $3C back.

The counts are where people and agents look:

- `sgemu-dev run GAME` prints them as `unanswered`, and `--board` runs a game on another board than the
  table's: `rom`, `ram8000:BYTES` or `basic` ([Development](../development.md)).
- The lab notes them for each run, and marks a run with such writes to be looked at ([the lab](../development.md#the-lab)).

**An example:** The Castle writes over 70,000 times to $8000–$9FFF in its first 300 frames on a ROM board.
That is RAM, and 8 KB is the window that it writes to. Then the sizes are tried with `--board`: the smallest
that the cartridge uses, or the one that a document gives, goes into the table with what was seen.

## Not there

- **Boards with banks,** for more than 48 KB.
- **The RAM adapters that were sold in Taiwan** are not documented in what we read.
- **The SF-7000,** the SC-3000's disk drive with its own RAM and ROM.
- **`/CONT`** (the cartridge's pin B11), which the SC-3000's PPI reads: it is always high here
  ([the SC-3000](sc-3000.md)).
