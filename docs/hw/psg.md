# The sound chip (SN76489)

The SG-1000 and SC-3000 make their sound with Texas Instruments' SN76489AN, a chip of its own on
the board. The Mark III, Master System, Game Gear and Mega Drive have Sega's version of it built
into their video chips. Both have three square-wave tone channels and one noise channel, each with
its own volume. The two kinds differ in their noise, in what they do at power on, and in whether
they hold the CPU on a write. The crate `forge-sn76489` emulates both, and knows no console: msemu
uses it too.

The Z80 writes to it at any port from $40 to $7F. It cannot be read. Its input clock is the Z80's
(3.579545 MHz on NTSC machines), and it divides that by 16, so it takes one step every 16 input
clocks: 223,722 steps a second.

## Where the facts are from

- **TI's data sheet** for the SN76489AN (Texas Instruments, Semiconductor Group): the tone counters
  and their formula, the attenuator's 2 dB steps, the noise rates and its two kinds, the byte
  formats, READY, the block diagram and the output stage. We read a scan of it.
- **SMS Power!'s [SN76489 page](https://www.smspower.org/Development/SN76489)**, by Maxim, and his
  earlier "SN76489 notes" (2003): what a data byte does to each register, the noise register of
  each kind (its width, taps, reset value), periods 0 and 1, and the Game Gear's stereo register.
  Maxim measured these on a Master System II, John Kortink on a BBC Micro, Charles MacDonald on a
  Master System, Game Gear, Mega Drive and SC-3000H, and Daniel Bienvenu on a ColecoVision.
- **Charles MacDonald's Sega SC-3000H hardware notes** (2004, on SMS Power!), sections 2 and 7: the
  clock, how READY is wired to the Z80, and what the chip does at power on.
- **SMS Power!'s forum thread
  ["SN76489/Sega PSG and CPU waits"](https://www.smspower.org/forums/17233-SN76489SegaPSGAndCPUWaits)**
  (2018): Charles MacDonald's test of READY on an SC-3000, and Tom Harte's reading of the Master
  System's schematic.

No other emulator's code was read for it. The crate's `README.md` lists what it rests on, and
each rule in its code names its source.

## The two kinds

| | TI's SN76489AN | Sega's |
|---|---|---|
| In | SG-1000, SC-3000 (also the Othello Multivision and ColecoVision) | Mark III, Master System, Game Gear, Mega Drive |
| Noise register | 15 bits | 16 bits |
| White noise feeds back | bits 0 and 1, into bit 14 | bits 0 and 3, into bit 15 |
| Noise register after a write to the noise control | $4000 | $8000 |
| "Periodic" noise repeats after | 15 shifts | 16 shifts |
| White noise repeats after | 32,767 shifts (derived) | 57,337 shifts (derived) |
| A tone period of 0 or 1 | not settled; sgemu holds the output high | holds the output high |
| READY on a write | low for about 32 input clocks | none |
| At power on | whatever its registers hold | silent, registers zero |

The two lengths of white noise are not in a source: they follow from the documented taps, and a
test counts them. TI's is the longest that a 15-bit register can have (2^15 − 1).

## Registers and writes

There are eight registers: a 10-bit tone period for each of channels 0 to 2, a 3-bit noise control
for channel 3, and a 4-bit attenuation for each of the four channels. TI's data sheet counts the
channels from 1 and its bits from the top; this page counts both from 0, the usual way.

A byte with bit 7 set is a **latch byte**, `1cctdddd`. Bits 6 and 5 choose the channel, bit 4 the
attenuation (1) or the tone or noise register (0), and that register is latched. Its low four bits
go into the register's low four bits. A byte with bit 7 clear is a **data byte**, `0-dddddd`, and
goes to the latched register: into the high six bits of a tone period, or into the low bits of an
attenuation or the noise control. A data byte never unlatches a register, so a program can write
the high bits of one tone period many times for a slide, and a data byte after a latched attenuation
or noise control is not ignored. Each byte changes its register at once: a tone period does not wait
for its second byte. Tone 0 is latched at power on.

For example, $8E then $0F set tone 0 to $0FE: $8E latches tone 0 and sets its low bits to $E, and
$0F sets its high six bits to $0F. $DF then $00 first silence channel 2, then set it to full volume.

## Tone channels

Each tone channel has a 10-bit counter that counts down once a step. When it reaches zero, it loads
the period again and flips the channel's output. So a half wave lasts `period` steps, and the tone
is the input clock divided by 32 times the period: $0FE gives 440.4 Hz, and $3FF, the lowest, 109
Hz, on an NTSC clock. A new period is taken when the counter next reaches zero.

A period of 0 or 1 holds the output high on Sega's chip, which games use to play samples by
changing the volume quickly. SMS Power!'s page says so, and doubts that TI's chip does the same;
sgemu does it on both, a guess for TI's.

## Noise

The noise channel plays the lowest bit of a shift register. At each shift, the register moves
right by one, and a new bit comes into its top: for **white noise**, the parity of its tapped bits;
for **"periodic" noise**, its lowest bit, so that it plays its own contents round in a loop as long
as it is. After a write to the noise control, only the top bit is set, so "periodic" noise is a
pulse of one shift in 15 or 16. Bit 2 of the noise control chooses white (1) or "periodic" (0), and
bits 1 and 0 the rate:

| Rate | Shifts |
|---|---|
| 0 | once in 32 steps (the input clock / 512) |
| 1 | once in 64 steps (/ 1024) |
| 2 | once in 128 steps (/ 2048) |
| 3 | once for each wave of tone channel 2, when its output rises |

The fixed rates come from a divider that runs on its own (TI's block diagram), so a change of rate
does not restart it. Any write to the noise control resets the shift register, also one that
writes the same value: SMS Power!'s page says so, from tests. TI's data sheet says "whenever the
noise control register is changed".

## Volume

Each channel's attenuation lowers its output by 2 dB a step, and 15 silences it. TI's data sheet
gives the four bits as 2, 4, 8 and 16 dB that add up, each within ±1 dB. 2 dB is a ratio of
10^(−0.1), about 0.794, in voltage. sgemu computes its levels from that rule; there is no
measurement of a real chip's curve.

## The Game Gear's stereo register

The Game Gear's port $06 chooses the side of each channel: bits 0 to 3 put channels 0 to 3 on the
right, and bits 4 to 7 on the left. $FF puts everything on both sides. It acts on the headphones
only: the Game Gear's speaker plays every channel. The core passes the byte with `Psg::stereo`.
On other machines it stays $FF, and both sides are the same.

## READY and /WAIT: how TI's chip holds the Z80

TI's chip needs about 32 cycles of its input clock to load a byte (data sheet, section 7). Its
READY output goes low at the start of the write and comes back when the byte is in. On the SG-1000
and SC-3000, READY is wired to the Z80's `/WAIT` (MacDonald, SC-3000H notes, section 7), so each write
holds the Z80; MacDonald confirmed that on an SC-3000. `Psg::write` returns how many input clocks
READY stays low: 32 for TI's chip, and 0 for Sega's. The chip's input clock is the Z80's, so a clock is
a T-state.

**sgemu's bus turns the 32 clocks into 30 wait states** (`psg_write` in `crates/sgemu-core/src/bus.rs`).
The Z80 drives `/IORQ` low early in T2 of the I/O cycle, and samples `/WAIT` in the automatic wait
state that every I/O cycle has, and then once in each wait state that it adds (the input/output cycles in
Zilog's manual). Taking READY to go low with `/IORQ` (guess), the samples come 1.5, 2.5, 3.5 and so on
clocks after the write. Those from 2.5 to 31.5 find READY low, and each adds a wait state: 30 of them.

Step by step, for `OUT ($7F),A` on an SG-1000, from T-state 0 of the instruction:

1. T-states 0 to 3: the opcode fetch ($D3). 4 to 6: the read of the port number, $7F.
2. T-state 7 is T1 of the I/O cycle, 8 is T2, and 9 the automatic wait. The Z80 crate tells the bus of the
   write at 9 (`forge_z80::Bus::output`), as it does for every I/O cycle ([the Z80](z80.md#time-and-the-bus)).
3. Port $7F has A7 high and A6 low, so it is the sound chip's. The bus runs the chip up to T-state 9, every
   step that starts before it, and gives it the byte. The register changes then.
4. The chip says 32, and the bus gives the Z80 30 wait states. They come after the automatic wait, so the
   I/O cycle takes 4 + 30 = 34 T-states, and the instruction 41 in place of 11.
5. The next instruction starts 30 T-states later than it would without the chip. The video chip and the
   sound chip go on counting in the meantime, so a game that writes many bytes to the sound chip in a row
   gets less done in a frame, as on a console.

Two things are not settled. The data sheet says "approximately" 32 cycles, and MacDonald thinks
that the chip looks at its bus once in 32 cycles, so the real hold may depend on when the write
comes. sgemu always gives 32. Sega's chip has no READY to the CPU: on the Master System's schematic,
/WAIT goes only to the cartridge port (Tom Harte), and MacDonald names the pause as a way to tell
the discrete chip from Sega's integrated chipsets. No test of ours measured either.

## How sgemu makes the sound

**It runs late and in batches.** The chip is behind the Z80 until something names a time: a write,
a stereo write or `Psg::run_to` makes every step that starts before that time, and the write then
takes effect. A step gives the output of the state at its start, then its counters count. Steps
start at input clocks 0, 16, 32 and so on since power on. Where nothing can change the output (no
counter reaches zero and the noise does not shift), many steps are made at once; a test makes the
same writes in one batch, in many small ones and one step at a time, and gets the same samples.

**A sample is the mean of five steps**, one per 80 input clocks (44,744 a second on NTSC), left
and right in turn. Taking the mean is our design: the chip's output changes at every step, and the
mean keeps each step's share.

**The level and centre are our design too.** At volume 0, a tone channel is −4,096 or +4,096 and
the noise channel 0 or +8,192. The chip's own output is never negative, and the machine's capacitor
takes its mean away; SMS Power!'s page suggests tones centred on zero to stand for that, and the
noise left at 0 and 1. So four channels at full volume stay between −12,288 and +20,480, inside the
16-bit range with room for msemu to mix in FM sound. Silence is 0.

The sample buffer is made once, with room for 4,096 stereo samples (more than four frames of a
50 Hz machine). What comes after a full buffer is dropped until the core takes the sound; the
chip runs on. Savestates hold the registers, counters, shift register, time and the sample being
made, in a section `SN76`; the sound already made is not in them.

## Gaps and guesses

- **The analogue side is not emulated:** the capacitors that make the output decay, the filters
  that differ between the Master System I, Master System II and Game Gear, and how loud the chip is
  against FM. SMS Power!'s page says that a Master System II clips the top three volume levels, from
  its author's recording; this was not measured, and sgemu does not do it.
- **The volume curve** is the 2 dB rule, not a measurement of a real chip.
- **TI's chip with a period of 0 or 1** holds its output high here, as Sega's does. That is a guess.
- **What the counters do with a period of 0** is not in a source. Here a counter with period 0
  loads again at every step, which matters only when tone 2 drives the noise (rate 3).
- **Which bit the noise plays:** SMS Power!'s page says in words that it is the bit shifted out,
  and in its example code that it is the lowest bit after the shift, one shift sooner. sgemu plays
  the lowest bit. Maxim also saw $4000 or $2000 after a reset now and then, which he puts down to
  shifts during the write.
- **TI's chip at power on** holds whatever was in it (MacDonald heard a tone of medium volume from
  a cold SC-3000H). sgemu starts silent, like Sega's chip. The stereo register's value at power on,
  the counters and the free-running noise divider are guesses too (all at rest).
- **When a byte takes effect:** TI's chip takes about 32 clocks to load it; sgemu changes the
  register at the time of the write.
- **READY** is always 32 clocks on TI's chip and none on Sega's, as above, and that it goes low with
  `/IORQ`, which makes 30 wait states, is a guess.
