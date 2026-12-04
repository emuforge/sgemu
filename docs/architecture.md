# Architecture

How sgemu is put together, and how its parts run and talk to each other.

## The parts

| Crate | What it is |
|---|---|
| `forge-z80` | The Zilog Z80, exact to each bus cycle. It knows no console. |
| `forge-tms9918` | TI's TMS9918A video display processor (TMS9929A for PAL), drawn lazily to the exact dot. |
| `forge-sn76489` | The SN76489 sound chip, TI's and Sega's, made in batches. |
| `sgemu-core` | The SG-1000 and SC-3000: the bus, the cartridge boards, the controllers and keyboard, and the frame. |

The chip crates are forge's (written for sgemu), and msemu uses two of them.

## Time

One crystal of 10.738635 MHz (NTSC) drives the VDP, and the VDP's CPUCLK output (a third of it)
drives the Z80 and the sound chip. So all time is in whole numbers:

| | Input clocks | |
|---|---|---|
| Z80 cycle | 3 | 3.579545 MHz |
| Dot | 2 | 342 in a line |
| Line | 684 | 228 Z80 cycles |
| Sound step | 48 | 16 Z80 cycles |
| Frame | 684 × 262 (NTSC), × 313 (PAL) | 59.92 and 50.16 a second: the PAL machine has the same crystal (MacDonald, section 2) |

**The Z80 leads.** It runs whole instructions until the frame's end. Every access names its own
cycle, and the bus catches up the chip that it reaches to that cycle before it answers. The VDP and
the sound chip run late, and nothing can see that: everything that reads them catches them up
first. The `/INT` line is asked at the cycle where the Z80 samples it, and the VDP answers from when
its next interrupt is due. A halted Z80 skips to that time in one step.

## How they talk

- **Z80 and memory:** the cartridge from $0000 to $BFFF, RAM above it (mirrored), as the board says.
- **Z80 and VDP:** ports $80 to $BF (data on even, control on odd), and `/INT`.
- **Z80 and sound:** writes to ports $40 to $7F.
- **Controllers:** ports $C0 to $FF ($DC and $DD), and the pause button on `/NMI`.

## Pictures, sound and savestates

A frame ends at the start of V-blank. The core gives the 256 × 192 picture as colour numbers and the
palette, the sound as 16-bit stereo, and its whole state through forge's `forge-state`.
