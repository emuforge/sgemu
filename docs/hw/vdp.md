# The video chip (TMS9918A)

The SG-1000 and SC-3000 draw their picture with Texas Instruments' TMS9918A video display
processor (the VDP), or its PAL sibling, the TMS9929A. It has 16 KB of memory of its own, which the
Z80 reaches only through two ports, eight registers that it can write, and a status register that
it can read. It draws a 256 x 192 picture of patterns and up to 32 sprites on a border of one
colour, and it interrupts the Z80 once a frame. The Master System's VDP grew out of it and still
has its modes. The crate `forge-tms9918` emulates it, and knows no console.

Its crystal runs at 10.738635 MHz. A dot takes two of its clocks, a line 342 dots (684 clocks),
and the Z80 runs at a third of it. The TMS9918A has 262 lines in a frame, 59.92 frames a second.
The TMS9929A has 313 lines from the same crystal (the PAL SC-3000H feeds it directly), so 50.16
frames a second.

## Where the facts are from

- **TI's data manual**, "TMS9918A/TMS9928A/TMS9929A Video Display Processors" (November 1982): the
  ports, registers, modes, table addresses, sprites, status, interrupt, access delays, line and
  frame timing, and the voltages of each colour. We read a scan of it.
- **TI's application report SPPA004A**, "TMS9928/29 and TMS9128/29 Interface to Color Monitors":
  how the colour-difference outputs are scaled, and the formula back to RGB.
- **Karl Guttag's documents** (he designed the chip), which Joe Zbiciak keeps at
  [spatula-city.org](http://spatula-city.org/~im14u2c/vdp-99xx/): Sergio Maggi's 1978 timing diagram
  of every memory slot of a line, Guttag's "Pattern and sprite processing" (1978), and his "Super
  Pattern Graphics Mode", the proposal that became Graphics II.
- **Sean Young**, "TMS9918A, almost complete description including undocumented features"
  (2002, on SMS Power!), with notes by Tursi and Charles MacDonald: what MSX programmers found, such
  as the undocumented modes and the read-ahead byte.
- **Charles MacDonald's** "Sega SC-3000H hardware notes" (2004) and "Sega Master System VDP
  documentation" (2002), on SMS Power!'s Development documents page: tests on a TMS9929A in an
  SC-3000H, and the line counts of the Master System's VDP.

No other emulator's code was read for it. The crate's `README.md` lists what it rests on, and each
rule in its code names its source, or says "guess".

## Ports

The Z80 sees two ports: data (the VDP's MODE pin low; even ports on the SG-1000) and control
(MODE high; odd ports).

- **Control writes come in pairs.** If bit 7 of the second byte is set, the first byte goes to
  register `second & 7`; bits 6 to 3 of the second byte are ignored. Otherwise the pair is an
  address: the first byte is its low 8 bits, the second's low 6 bits its high 6. With bit 6 of the
  second byte clear, the VDP reads the byte at the address into its read-ahead buffer and counts
  the address up. TI says that a register write "destroys" the address; sgemu leaves it at the
  pair's 14 bits, as for an address (a guess).
- **A status read, a data read or a data write** starts the pair again, so a lone first byte is
  forgotten (TI for the status read; Young for the data port).
- **There is one address,** for reading and writing. A data write stores the byte there and counts
  the address up; the byte also becomes the read-ahead byte (MacDonald). A data read gives the
  read-ahead byte, and the VDP then reads the next one and counts up. After $3FFF comes 0.
- **The 4/16K bit** (register 1, bit 7) changes how the VDP sends addresses to its memory chips: in
  4K mode, address bit 12 goes where bit 6 goes in 16K mode, and bits 6 to 11 one place up. All of
  memory is still reached, in another order, so bytes written in one setting are elsewhere in the
  other (MacDonald, measured on a TMS9929A). `Vdp::vram()` gives memory in 16K mode's order.

## Registers

TI numbers bits from the top; here bit 0 is the lowest, the usual way.

| Register | Bits | Meaning |
|---|---|---|
| 0 | 1: M3, 0: external video | M3 selects Graphics II. The SG-1000 has no external video. |
| 1 | 7: 4/16K, 6: BLANK, 5: IE, 4: M1, 3: M2, 1: SIZE, 0: MAG | BLANK clear shows only the backdrop. IE lets the frame flag pull `/INT` low. M1 is text, M2 multicolour. SIZE makes sprites 16 x 16, MAG doubles them. |
| 2 | 3-0 | Name table at `R2 x $400` |
| 3 | 7-0 | Colour table at `R3 x $40` |
| 4 | 2-0 | Pattern table at `R4 x $800` |
| 5 | 6-0 | Sprite attribute table at `R5 x $80` |
| 6 | 2-0 | Sprite pattern table at `R6 x $800` |
| 7 | 7-4: text colour, 3-0: backdrop | The backdrop is also text mode's colour 0. |

The other bits are not kept: TI marks them 0, and Young and MacDonald found that they do nothing.
Reset clears registers 0 and 1, so the screen starts blanked; what the others, the status and the
memory hold at power on is not documented (sgemu: zeros).

## Modes

M1, M2 and M3 select the mode. TI documents four. Young found what the other four do, and
MacDonald's table agrees; Young's names count M3 as "mode 2" and M2 as "mode 3".

| M1 | M2 | M3 | Mode | Screen |
|---|---|---|---|---|
| 0 | 0 | 0 | Graphics I | 32 x 24 patterns of 8 x 8; a colour pair for each group of 8 names |
| 0 | 0 | 1 | Graphics II | 32 x 24 patterns, a separate table for each third of the screen, a colour pair for each pattern row |
| 0 | 1 | 0 | Multicolour | 64 x 48 blocks of 4 x 4 |
| 1 | 0 | 0 | Text | 40 x 24 characters of 6 x 8 in two colours; no sprites |
| 0 | 1 | 1 | Multicolour with thirds (undocumented) | Multicolour, with Graphics II's three pattern tables |
| 1 | 0 | 1 | Text with thirds (undocumented) | Text, with Graphics II's three pattern tables |
| 1 | 1 | x | Bars (undocumented) | In each character 4 dots of the text colour, 2 of the backdrop; no tables, no sprites |

The tables, for the screen's line `y` (0 to 191), column `c` and the name `n` read from the name
table (TI's table 3-2):

- **Name:** `R2 x $400 + (y / 8) x 32 + c`; in text modes `(y / 8) x 40 + c`.
- **Graphics I:** colour byte at `R3 x $40 + n / 8`; pattern byte at `R4 x $800 + n x 8 + y % 8`.
  A 1 bit takes the colour byte's high four bits, a 0 its low four.
- **Graphics II:** the third `t = y / 64` is put above the name, `t x 256 + n`. The pattern byte is
  at `(R4 bit 2) x $2000 + (t x 256 + n) x 8 + y % 8`, and the colour byte at
  `(R3 bit 7) x $2000 + (t x 256 + n) x 8 + y % 8`. TI says that the other bits of R3 and R4 must
  be 1s. When they are not, each is ANDed with the address bit that it stands over: R4's bits 1
  and 0 with the third, R3's bits 6 to 0 with the top seven bits of `(t x 256 + n) x 8`. So a game
  can fold the three thirds onto one table (Young; Guttag's proposal says the tables can be
  shortened "by values loaded into the table base register").
- **Multicolour:** the pattern byte at `R4 x $800 + n x 8 + (y / 4) % 8`; its high four bits colour
  the left four dots, its low four the right four. TI's text and figure say so; Young has them the
  other way round, and sgemu follows TI.
- **Text:** the pattern byte as in Graphics I; its top six bits are drawn, with register 7's two
  colours.
- The undocumented modes with thirds form their pattern addresses as Graphics II does.

Colour 0 is transparent: the plane behind shows. Behind the patterns is the backdrop, and where the
backdrop is 0 too, the picture is black. The picture that the crate gives is colour numbers, 0 for
that black.

## Colours

TI gives each colour's luminance Y and colour differences R-Y and B-Y as fractions of the
white-to-black swing (table 2-3; 0.47 is no colour). TI's application report says that the VDP's
R-Y output is R-Y divided by 1.14, and its B-Y output B-Y divided by 2.03, and that G follows from
Y = 0.30 R + 0.59 G + 0.11 B. So `palette()` makes each colour as

- R = Y + 1.14 (R-Y - 0.47)
- B = Y + 2.03 (B-Y - 0.47)
- G = (Y - 0.30 R - 0.11 B) / 0.59

limited to 0 to 1. Several colours go past 1 and are cut there. The table is the TMS9928A's and
TMS9929A's: the SG-1000's TMS9918A makes composite video itself, and TI gives its colours only as a
luminance and a chrominance amplitude, without the phase.

## Sprites

There are 32, each with 4 bytes in the attribute table: vertical position, horizontal position,
pattern name, and a tag with the early clock bit (7) and the colour (3 to 0). Sprite 0 is in front.
They are drawn in every mode but the text ones, and not while the display is blanked.

- **Where:** a sprite shows one line below its vertical position, so 255 (-1) puts its top row on
  line 0, and values from about 225 let it come in from the top. Its left edge is its horizontal
  position, or 32 dots further left with the early clock bit, so that it can come in from the left.
- **Size:** 8 x 8 from 8 bytes, or 16 x 16 with SIZE from 32 bytes at the name with its low two bits
  clear: the left column's 16 rows, then the right column's. MAG draws each bit as 2 x 2 dots.
- **Search:** during each line the VDP reads every sprite's vertical position in turn and finds the
  sprites of the next line: those where the line's count minus the position, in 8 bits, is less than
  their height. Four are kept. A fifth stops the search, sets the **fifth sprite flag** (unless the
  frame flag is set) and puts its number in the status register; it and all after it are not drawn
  on that line. A vertical position of 208 stops the search, and that sprite and all after it are
  not drawn at all. While the fifth sprite flag is clear, the number in the status register is that
  of the sprite where the search stopped: the fifth, the one at 208, or 31 (Young, who says that he
  did not check it fully). Sprites of colour 0 and sprites off the sides count.
- **Then,** for each of the (up to) four found sprites, the VDP reads its vertical position again
  (which gives the row of its pattern), its horizontal position, name and tag, and one or two
  pattern bytes, in the blanking at the end of the line. They are drawn on the next line.
- **Coincidence:** where two of the shown sprites have a pixel on the same dot, the coincidence
  flag is set, whatever their colours, when that dot is drawn. A fifth sprite that is not drawn
  does not coincide. A sprite of colour 0 is invisible, and the sprite behind it shows through.

The searches made are those for lines 0 to 192: TI says that the fifth sprite flag is set on
"lines 0 to 192". Line 192's search is made, and its sprites are not drawn (our reading).

## A line

A memory cycle is 2 dots, so the VDP has 171 slots in a line. Its horizontal counter counts 0 to
295 and then 466 to 511 (Maggi's diagram). sgemu counts dots 0 to 341 from the counter's 0. The
blanking and sync take 58 dots, from count 284 to 0 (Maggi; TI's table 3-3 gives the same 58);
then come 13 dots of left border, 256 of picture and 15 of right border (table 3-3). In text mode
the borders are 19 and 25 dots around its 240, so its characters start 6 dots into the 256 of the
picture (Young says 8: sgemu follows TI).

| Dots | Graphics and multicolour modes |
|---|---|
| `8c`, `8c+4`, `8c+6` (c = 0 to 31) | column `c`'s name, colour and pattern |
| `8c+2` | the CPU (c a multiple of 4), else a sprite's vertical position: sprites 8 to 31 in order |
| `13 + 8c` | column `c` goes into the shift register and starts to show |
| 256, 288-294, 318-324 | the CPU |
| 258-316 | the four found sprites: 6 reads each (vertical position, horizontal, name, tag, two pattern bytes) |
| 326-340 | vertical positions of sprites 0 to 7, for the line after next |

The colour byte waits in a buffer and moves on with the pattern byte (Guttag), so column `c + 1`'s
colour read does not change column `c`. In text mode, character `c`'s name is read at `12 + 6c`, the
CPU's slot is `14 + 6c`, the pattern is read at `16 + 6c`, and it shows from `19 + 6c`. Maggi's
diagram draws a name, a CPU slot and a pattern in each 6 dots, but not where they sit against TI's
border: sgemu puts them as late as a two-stage pipe allows (a guess). In blanked lines and the
border, every other slot is the CPU's.

So a write in the middle of a line shows where it would: a register write changes every dot drawn
or read after it, and a memory write changes every read after its slot.

## A frame

| Lines | TMS9918A (TI, table 3-3) | TMS9929A |
|---|---|---|
| Picture | 192 | 192 |
| Bottom border | 24 | 48 |
| Bottom blanking | 3 | 3 |
| Vertical sync | 3 | 3 |
| Top blanking | 13 | 13 |
| Top border | 27 | 54 |
| In all | 262 | 313 |

For the TMS9929A, TI gives 313 lines and the blanking and sync times (191.09, 191.09 and 828.04
microseconds: 3, 3 and 13 lines), and 18.70 ms of picture and border (294 lines), but not how the
border is split. The 48 and 54 are MacDonald's measurement of the Master System's VDP in its 192-line
PAL mode, which has the same blanking; that the TMS9929A splits it the same way is a guess. Nothing
in the chip shows the split to the CPU.

sgemu counts lines from the first line of the picture, and time from power on, which it puts at
the first dot of line 0 (where reset leaves the counters is not documented).

## Status and interrupt

The status register holds the **frame flag** (bit 7), the **fifth sprite flag** (6), the
**coincidence flag** (5) and a sprite number (4 to 0). A status read clears the three flags.

- The frame flag is set at the end of the last line of the picture. sgemu sets it with the first dot
  of line 192: a read whose time is that dot's start does not see it yet, one a clock later does.
  The documents do not place it more exactly.
- `/INT` is low while the frame flag and IE are both set. So it stays low until the status is read,
  and setting IE while the flag is set takes it low at once (Young).
- TI warns that a status read at any time clears the frame flag, so a program that polls can miss
  it.

## The CPU's slots

The VDP lets the CPU at its memory only in some slots. TI (section 2.1.5 and table 2-2): the access
starts about 2 microseconds after the port access, and then waits for a slot: up to 5.95
microseconds in the graphics modes, 1.1 in text mode, 1.5 in multicolour, and none while blanked or
in the 4.3 ms after the frame interrupt. TI's timing requirements (section 5.4) ask for 8
microseconds between two memory accesses (2 for others).

sgemu does the access at the first CPU slot at least 22 clocks (2.05 microseconds) after the port
access, from the slot tables above. TI does not say what happens when the CPU comes again sooner
than that, so the earlier access is then done at once, and every access is accepted.

## Gaps and guesses

- **Where the slots are** is read from Maggi's 1978 hand drawing, which was made while the chip was
  designed. No measurement of a TMS9918A's slots was found. Where a pulse sits between two marks,
  the slot is a guess, as is text mode's place against the border.
- **The 2-microsecond delay** is "approximately" in TI's manual; 22 clocks is our choice.
- **Accesses faster than TI allows** are all accepted here. On hardware they are known to go wrong,
  but no document says how.
- **When the frame flag rises** within line 191's end or line 192's start, and when SIZE and MAG are
  sampled for a line's sprites (sgemu: when a sprite's position is read again).
- **Coincidence off the screen:** TI says that sprites "partially or completely off the screen are
  also considered", without saying whether their dots outside the picture are compared. sgemu
  compares only the picture's 256 dots.
- **The search for line 192**, and where the search starts when the display is turned on in the
  middle of a line (sgemu: it goes on from the sprite whose slot comes next).
- **The TMS9929A's border split**, above.
- **Power on:** where in the frame, and what the registers, status and memory hold.
- **Colours** of the TMS9918A's own composite output, above.
- **No test ROM** for the TMS9918 with a licence that allows it was found; the crate's tests are
  made from the documents. ZEXALL for the Master System (GPL-2.0, run only) prints its results in
  text mode on the SG-1000, and that page looks right; it checks nothing else of the chip.
