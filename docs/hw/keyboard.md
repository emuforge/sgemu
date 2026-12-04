# The SC-3000's keyboard (8255 PPI)

The SC-3000 is an SG-1000 with a keyboard. Its 62 keys and its two joysticks are wired into one
matrix of 8 rows and 12 columns, which the Z80 reads through an Intel 8255 PPI (programmable
peripheral interface). A 63rd key, RESET, is on the Z80's `/NMI`. The SG-1000 has no PPI: its
joypads are read on ports of their own (`crates/sgemu-core/src/input.rs`).

In sgemu, the PPI is `crates/sgemu-core/src/ppi.rs`, the matrix and the names of the keys are
`keyboard.rs`, and how the SC-3000's ports are decoded is in `bus.rs`.

## Where the facts are from

- **Charles MacDonald, "Sega SC-3000H hardware notes"** (2004, on SMS Power!), section 4 (which
  devices answer at each port) and section 5 (ports A, B and C, the control register, the matrix,
  ghosting and the RESET key). He took the meaning of the PPI's pins from Marc Le Dourain's SF-7000
  page, and checked what he could on his own SC-3000H. Everything below is his unless it says
  otherwise.
- **Intel's 8255A data sheet**: the control word (a mode word or the setting of one bit of port C),
  that reset makes every port an input, that a mode word clears the output latches, and mode 0.
- **SMS Power!'s "Keyboard" page**, a copy of MacDonald's section 5 that adds the port numbers $DC,
  $DD and $DE. It adds no other fact.
- **What games do**, with `sgemu-dev --sc3000 --type` (its usage says how): which way the bits
  go, and the RAM of the BASIC cartridges.

No other emulator's code was read for it.

## Ports

On the SC-3000 the devices are not told apart by two address lines, as on the SG-1000, but by
one each: the PPI answers where A5 is low, the VDP where A6 is, and the sound chip where A7 is. So
the ranges overlap:

| Ports | PPI | VDP | Sound chip | A read gives |
|---|---|---|---|---|
| $00–$1F | yes | yes | yes | the PPI's and the VDP's bytes together |
| $20–$3F | | yes | yes | the VDP |
| $40–$5F | yes | | yes | the PPI |
| $60–$7F | | | yes | the open bus |
| $80–$9F | yes | yes | | the PPI's and the VDP's bytes together |
| $A0–$BF | | yes | | the VDP |
| $C0–$DF | yes | | | the PPI |
| $E0–$FF | | | | the open bus |

A write goes to every device that answers. Within its range, the PPI's register is chosen by A1
and A0 (port A, B, C, control: $DC to $DF), and the VDP's by A0. The sound chip cannot be read.

- **The PPI and the VDP together**: MacDonald saw the PPI's byte "with a few bits corrupted", as
  both drive the bus. sgemu gives the two bytes ANDed (guess: a low level wins), and the VDP takes
  the read as its own.
- **The open bus**: MacDonald found the byte that the Z80's last refresh cycle read, from the
  address in its I and R registers. The Z80 crate does not tell the bus that address, so sgemu
  gives $FF there (gap).

## The PPI

| Port | Direction | Bits |
|---|---|---|
| A ($DC) | input | 0–7: columns 0 to 7 of the chosen row |
| B ($DD) | input | 0–3: columns 8 to 11; 4: `/CONT` from the cartridge's pin B11; 5: the printer's FAULT; 6: its BUSY; 7: the cassette's input |
| C ($DE) | output | 0–2: the row, through a 74LS145; 3: the cassette's output; 5–7: the printer's DATA, `/RESET` and `/FEED`; 4: nothing |
| control ($DF) | write only | reads $FF |

Port A and port B's bits 0 to 6 have pull-ups, and are low while active. With nothing on the
cassette and printer ports, port B's bits 7, 6 and 5 read 0, 1 and 1. sgemu reads bit 4 as 1 (guess:
no cartridge here pulls it low). The cassette and the printer are not emulated.

Software writes $92 to the control register (ports A and B inputs, C an output, all in mode 0) and
then the row to port C: 7 for the joysticks. The 8255 starts with every port an input, and then
nothing drives the 74LS145's inputs. sgemu takes them as high, as a TTL input that is left open
reads (guess), so row 7 is read: SG-1000 games, which do not know the PPI, read their joysticks on
an SC-3000 this way, and the twelve that were tried do.

Port C reads its latch for its bits that are outputs, and 1 for those that are inputs (guess). Ports
A and B read their latches while they are outputs (guess: MacDonald says so only of port C). Modes 1
and 2, where port C becomes handshake lines, are not emulated: a port works as in mode 0 whatever
its group's mode is. Nothing that MacDonald describes uses them.

## The matrix

Rows 0 to 6 are the keys, and row 7 the joysticks. A column reads 0 while a key joins it to the
chosen row. By column:

| Column | Port bit | Rows 0, 1, 2, 3, 4, 5, 6 |
|---|---|---|
| 0 | A0 | 1, 2, 3, 4, 5, 6, 7 |
| 1 | A1 | Q, W, E, R, T, Y, U |
| 2 | A2 | A, S, D, F, G, H, J |
| 3 | A3 | Z, X, C, V, B, N, M |
| 4 | A4 | ENG DIER'S, SPACE, HOME CLR, INS DEL, –, –, – |
| 5 | A5 | `,`, `.`, `/`, π, down, left, right |
| 6 | A6 | K, L, `;`, `:`, `]`, CR, up |
| 7 | A7 | I, O, P, `@`, `[`, –, – |
| 8 | B0 | 8, 9, 0, `-`, `^`, YEN, BREAK |
| 9 | B1 | –, –, –, –, –, –, GRAPH |
| 10 | B2 | –, –, –, –, –, –, CTRL |
| 11 | B3 | –, –, –, –, –, FUNC, SHIFT |

Row 7 has the two joysticks: up, down, left, right, the left and the right trigger of the first on
columns 0 to 5, and the same of the second on columns 6 to 11. They are the SG-1000's pads, with the
same bits.

**Pressed reads 0.** MacDonald's section 5 says that the inputs are pulled up and active low, and
that an unused place "always returns 1", but also, above his table, that a pressed key "returns
one". sgemu follows the first. What games do settles it: SC-3000 BASIC types what is pressed this
way, and with the bits the other way round it sees every key held at once and fills the screen with
"GOTO" (the word of one of its FUNC keys).

**Ghosting.** There are no diodes, so a held key joins its row to its column, and a column reads 0
when held keys make a path from it to the chosen row. MacDonald gives two rules, each one step of
such a path: with 1, Q, A and Z held, 2 makes W, S and X look held; and with 1, 2, 3 and 4 held, Q
makes W, E and R look held. The joysticks take part too. That a longer path does the same is a
guess from the circuit. Tests check both of his examples and a longer path.

**RESET** is on `/NMI`, through the MITEC-2 chip. MacDonald does not know which level its line
has. sgemu makes the NMI when the key is pressed, and nothing when it is let go (guess). It is the
pause button of SG-1000 games, whose pause code is at $0066.

## The keys of the player's keyboard

`apps/sgemu` gives forge-app the SC-3000's keys (forge-app's `Console::keys` and `set_keys`), only
while the machine is the SC-3000. Letters, digits and the signs that a US keyboard has are where it
has them. The others are near where the SC-3000 has them:

| SC-3000 | Player's keyboard |
|---|---|
| A–Z, 0–9, `,` `.` `/` `;` `-` `[` `]`, SPACE | the same |
| `:` | `'` |
| `^` | `=` |
| `@` | `` ` `` (before 1) |
| YEN | `\` |
| CR | Enter, and Enter on the number pad |
| SHIFT, CTRL | either Shift, either Ctrl |
| GRAPH | left Alt |
| FUNC | right Alt |
| HOME CLR | Home |
| BREAK | End |
| π | Page Up |
| ENG DIER'S | Page Down |
| INS DEL | Backspace, Delete and Insert |
| the four arrows | the arrows |
| RESET | F9 (the app's reset key) and the pause button |

Keys that are also buttons of the controller press those too, as forge-app's keyboard is player 1's
pad: the arrows, W, A, S, D, Z and X move the first joystick as well. Enter is the pause button of
the controller, which would be RESET on the SC-3000, so it is only CR there. The joysticks stay on
the gamepads.

## BASIC and other cartridges with RAM

Each SC-3000 program in the No-Intro set was run on the SC-3000, first as ROM only and then on RAM
boards (`sgemu-dev --board`), with keys typed. Seven need RAM, and are in the table of boards
(`crates/sgemu-core/src/cartridge.rs`, with what was seen for each): BASIC Level III (Europe and
Japan, 16 KB), BASIC Level II (2 KB), Home BASIC (16 KB), Electronic Salesman (8 KB) and Music Editor
(Europe and Japan, 8 KB). The sizes are what each one uses, or the window that it writes to; only
BASIC Level III (Europe) has a document behind it (MacDonald's Level III A, section 3). The other 20
run as ROM only. 26 of the 27 answer the keys. Electronic Salesman (a prototype) shows its title and
stays there, whatever was pressed, on each of the boards that were tried: why is not known.

The Othello Multivision's games run as ROM only, on both machines, with no writes to their slot.

## Not there yet

- The cassette and the printer (port B's bits 5 to 7, port C's bits 3 and 5 to 7).
- The byte of the Z80's refresh cycle on the open bus.
- The SK-1100, the keyboard that plugs into the SG-1000 II, and the SF-7000.
- The keys' legends with SHIFT, GRAPH and the Japanese letters are not in what we read. `sgemu-dev
  --type` takes the shifted signs of a Japanese keyboard (`"` is SHIFT and 2), and BASIC typed them
  as such.
