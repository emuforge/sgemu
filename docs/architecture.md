# Architecture

How sgemu is put together, and how its parts run and talk to each other. [The hardware](hw/README.md) has
a page for each part.

## The parts

| Crate | What it is |
|---|---|
| `forge-z80` | The Zilog Z80, exact to each bus cycle. It knows no console. |
| `forge-tms9918` | TI's TMS9918A video display processor (TMS9929A for PAL), drawn late and exact to the dot. |
| `forge-sn76489` | The SN76489 sound chip, TI's and Sega's, made in batches. |
| `sgemu-core` | The SG-1000 and SC-3000: the bus, the cartridge and its board, the pads, the SC-3000's PPI and keyboard, and the frame. |
| `apps/sgemu` | The app: forge's `forge-app`, told what the SG-1000 and SC-3000 are, plus default-built optional extras. Standalone, `--control`, `--core`, and the `CORE` struct that front ends load. |
| `apps/sgemu-libretro` | The loadable native core: dual-exports libretro (`retro_*`) via `forge-libretro` and the emuforge C API (`emuforge_*` v0.2) via `forge-c`, with embedded icon and controller layout assets. |
| `apps/sgemu-wasm` | The WebAssembly core: forge's `forge-wasm` zero-import adapter over `sgemu::CORE`. |
| `apps/sgemu-dev`, `apps/sgemu-lab` | Tools without a window: timing, pictures, board discovery, build comparison, and the compatibility lab ([Development](development.md)). |

The chip crates are forge's (written for sgemu), and msemu uses the Z80 and the sound chip.
`sgemu-core` has no window, sound device, clock or file. It takes the buttons and keys for a frame, and
gives the picture, the sound and its state. The same game, settings and buttons give the same output on
every machine.

## Time

One crystal of 10.738635 MHz drives the video chip, and the video chip's CPUCLK output, a third of it, drives
the Z80 and the sound chip (MacDonald, "Sega SC-3000H hardware notes", section 2). So all time is in whole
numbers of the crystal's clocks:

| | Crystal clocks | |
|---|---|---|
| Z80 cycle (T-state) | 3 | 3.579545 MHz |
| Dot | 2 | 342 in a line |
| Line | 684 | 228 Z80 cycles |
| Sound step | 48 | 16 Z80 cycles |
| Sound sample | 240 | 80 Z80 cycles: 44,744 a second |
| Frame | 684 × 262 (NTSC), 684 × 313 (PAL) | 59.92 and 50.16 a second |

The PAL machine has the same crystal, so its frame has more lines and the same clocks (MacDonald, section 2;
[the video chip](hw/vdp.md)). The core counts time in Z80 cycles from power on; the video chip counts its own
clocks, three for each.

## A frame

`Console::run_frame` runs from where the last frame ended to the **first dot of line 192**, where the
picture's last line is done and the video chip's frame flag rises. In order:

1. The sound of the last frame is cleared, and the pads' buttons and the SC-3000's keys are set for this
   frame. They do not change within it.
2. If the pause button (or the SC-3000's RESET key) was not held in the last frame and is now, the Z80's
   `/NMI` gets an edge.
3. **The Z80 runs whole instructions** until its cycle count reaches the frame's end. Each access names the
   T-state that it is in, and the bus answers it (below).
4. The video chip is caught up to the Z80's last cycle, which finishes the picture, and so is the sound chip.
5. The front end takes the picture (256 × 192 colour numbers and the palette) and the sound (16-bit stereo).

The Z80 takes an interrupt only between two instructions, at the start of a step, so the frame's interrupt
is taken at the start of the next call, and the game's code for it runs with the next frame's buttons. The first frame after power on has 192 lines, as power on is at the first line of the
picture ([the video chip](hw/vdp.md#a-frame)).

## How the parts talk

**The Z80 leads, and the others run late.** The bus is the only way between them. Every access tells it
the T-state that the Z80 samples `/WAIT` in ([the Z80](hw/z80.md#time-and-the-bus)), and the bus catches the
chip that it reaches up to that moment before it answers, where the answer depends on it (below).

| Between | Where they meet | What passes |
|---|---|---|
| Z80 and cartridge | memory, $0000–$BFFF (and $C000–$FFFF on the `Basic` board) | ROM reads, and the board's RAM ([memory and cartridges](hw/cartridges.md)) |
| Z80 and RAM | memory, $C000–$FFFF | 1 KB or 2 KB, seen again through all of it |
| Z80 and video chip | ports $80–$BF on the SG-1000 (where A6 is low on the SC-3000), even for data and odd for control; and `/INT` | bytes to and from its 16 KB of memory, its registers and status; the frame interrupt ([the video chip](hw/vdp.md)) |
| Z80 and sound chip | writes to ports $40–$7F (where A7 is low on the SC-3000); READY on the Z80's `/WAIT` | the chip's registers; 30 wait states for each write ([the sound chip](hw/psg.md#ready-and-wait-how-tis-chip-holds-the-z80)) |
| Z80 and pads | reads of ports $C0–$FF on the SG-1000; the pause button on `/NMI` | the buttons ([controllers](hw/controllers.md)) |
| Z80 and PPI (SC-3000) | ports where A5 is low ($DC–$DF) | the keyboard's matrix and the joysticks ([the keyboard](hw/keyboard.md)); the RESET key on `/NMI` |
| Video chip and Z80's clock | CPUCLK | the Z80 and the sound chip run at a third of the crystal |
| Video chip and sound chip | nothing but the clock | |

The SC-3000 decodes its ports by one line for each device, so some ports reach two or three of them
([the SC-3000](hw/sc-3000.md#ports)).

### Who holds up whom

- **The sound chip holds the Z80.** TI's chip keeps READY low for about 32 clocks after a write, and READY
  is the Z80's `/WAIT`. sgemu gives 30 wait states for each write.
- **The video chip holds nobody.** It lets the Z80 at its memory only in some slots of a line, and the Z80
  is not made to wait for them: a port access is done in the first free slot at least 22 clocks later, and
  one that comes again sooner is done at once ([the video chip](hw/vdp.md#the-cpus-slots)).
- Nothing holds the video chip or the sound chip. Nothing else drives `/WAIT`.

### Interrupts

- **`/INT`** is the video chip's: low while its frame flag and its IE bit are set. The Z80 samples it in
  the last T-state of an instruction, from the time that the video chip says it can next go low on, or after
  a write, a port access or an interrupt; before that time it is high. The video chip answers from when its
  next flag is due, without drawing. Games use interrupt mode 1, at $0038. What the bus holds in the acknowledge is not known, and is
  $FF here (guess).
- **`/NMI`** is the pause button on the SG-1000 and the RESET key on the SC-3000: an edge when it is
  pressed, and the Z80 goes to $0066.

## What runs late, and why nothing can see it

- **The video chip** draws only when something names a time: a register write, a status read, or the end
  of the frame. Then it draws every dot that starts before that time, in the order that the chip would, so a
  register written in the middle of a line changes every dot after it. A write to its memory draws nothing:
  it waits in a queue and goes in when the drawing reaches the write's time, so the dots before it still see
  the old byte. A read of its memory takes the byte that memory holds after the writes before it. Nothing
  outside the chip can see a dot before it is drawn, as everything that reads the picture or the status
  catches it up first. `/INT` is answered from the
  time that the flag is due, which does not depend on drawing. A test compares drawing late with drawing dot
  by dot over random accesses.
- **The sound chip** makes its steps only when it is written to, and at the end of the frame. Nothing can
  read it, and its sound leaves the core only at the end of the frame, so the batches cannot be seen. A test
  makes the same writes in one batch, in many and step by step, and gets the same samples.
- **A halted Z80** skips to the first cycle where `/INT` could go low, or to the frame's end. A test runs a
  halted CPU both ways, NOP by NOP and skipping.

## Savestates

Savestates use forge's `forge-state`: root section `SGCO` (v1) wrapping `Z80 ` (v1), `SGBS` (v2,
still reading v1), and `pause_held`, with `SGBS` nesting `VDP ` (v1) and `SN76` (v1). See
[Savestates](savestates.md) for the exact file wrapper, section table, validation, and
layout-pinning tests.

A state can be saved and loaded at the end of any frame. The lab's `steady` check runs a game twice, and once
more from a state saved halfway, and compares the whole state every second ([the lab](development.md#the-lab)).
