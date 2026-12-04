# The SC-3000's keyboard (8255 PPI)

The SC-3000 is an SG-1000 with a keyboard. Its 62 keys and its two joysticks are wired into one
matrix of 8 rows and 12 columns, which the Z80 reads through an Intel 8255 PPI (programmable
peripheral interface). A 63rd key, RESET, is on the Z80's `/NMI`. The SG-1000 has no PPI: its
joypads are read on ports of their own.

In sgemu, the PPI is `crates/sgemu-core/src/ppi.rs`, the matrix and the names of the keys are
`keyboard.rs`, and how the SC-3000's ports are decoded is in `bus.rs` ([the SC-3000](sc-3000.md)). The
SG-1000's pads are on [the controllers](controllers.md) page.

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
- **What a program does**, with `sgemu-dev --sc3000 --type` (its usage says how): which way the bits
  go (below).

No other emulator's code was read for it.

## Ports

The PPI answers at every port where address line A5 is low, and A1 and A0 choose its register: port A, B, C
and control, at $DC to $DF and again in every range of 32 where A5 is low. The video chip and the sound chip
answer in some of the same ranges: [the SC-3000](sc-3000.md#ports) has the whole table, and what a read
gives where two devices answer.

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
an SC-3000 this way.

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
one". sgemu follows the first. A program settles it: SC-3000 BASIC types what is pressed this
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

BASIC and some other programs for the SC-3000 have RAM on their boards. sgemu knows which from its own table,
and [memory and cartridges](cartridges.md#the-table) has the boards and how they were found.

## Not there yet

- The cassette and the printer (port B's bits 5 to 7, port C's bits 3 and 5 to 7).
- The byte of the Z80's refresh cycle on the open bus.
- The SK-1100, the keyboard that plugs into the SG-1000 II, and the SF-7000.
- The keys' legends with SHIFT, GRAPH and the Japanese letters are not in what we read. `sgemu-dev
  --type` takes the shifted signs of a Japanese keyboard (`"` is SHIFT and 2), which is a guess for
  the SC-3000.
