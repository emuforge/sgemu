# SG-1000 and SC-3000 games

sgemu plays games for Sega's SG-1000, SG-1000 II and SC-3000, from their `.sg` and `.sc` files or a
`.zip` with one in it, on NTSC and PAL machines. On the SC-3000, the player's keyboard (or an
on-screen virtual keyboard on a gamepad) is its keyboard. [Status](status.md) says what is
implemented today, and [Using sgemu](using.md) covers controls, settings, and platforms.

## Where it comes from

sgemu is **our own implementation, written from public documentation and tests**, and not a port of
another emulator. It rests on the research of **Charles MacDonald** (his SC-3000H hardware notes,
which give the memory map, the ports, the keyboard and the clocks), **SMS Power!** and its
contributors, **Texas Instruments**' data sheets for the video and sound chips, **Zilog**'s Z80
manual, **Intel**'s 8255 data sheet, **Karl Guttag**, who designed the video chip, and
**Sergio Maggi**'s timing diagram of it, **Sean Young** on the Z80 and the video chip,
**Patrik Rak**'s z80test, **Maxim** on the sound chip, and others.
[The credits](../ATTRIBUTION.md) say what each did, and [How it was made](how-it-was-made.md) says
how.

## What we added

- **The chips are exact, and cheap.** The Z80 is exact to each bus cycle, and the video chip is
  drawn to the dot, so a change in the middle of a line shows where it would. Both run late and
  catch up only when something could see it: after optimization, the core runs in 0.56 of its
  earlier time across five benchmark runs (about 1/100 of one desktop core for real time), and the
  whole standalone app used about 3.8% of one core ([Performance](performance.md)).
- **The sound chip holds the Z80, as on the console.** Each write to it costs the Z80 30 cycles
  more ([the sound chip](hw/psg.md#ready-and-wait-how-tis-chip-holds-the-z80)).
- **The SC-3000's keyboard**, with its matrix, ghosting, host keyboard mapping, on-screen virtual
  keyboard overlay, and BASIC's boards with RAM ([the keyboard](hw/keyboard.md),
  [Using sgemu](using.md)).
- **Our own table of boards,** made from what each cartridge writes, with manual mapper overrides
  and a lab that finds the next ones
  ([memory and cartridges](hw/cartridges.md#how-a-board-with-ram-is-found)).
- **The chips are crates of their own** in forge (`forge-z80`, `forge-tms9918`, `forge-sn76489`),
  shared with msemu.
