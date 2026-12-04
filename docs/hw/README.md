# The hardware

A page for each part of the SG-1000 and SC-3000, and each format of their games. Each one says what the part
does, how sgemu emulates it, where its facts are from, and what is missing or a guess.
[Architecture](../architecture.md) says how the parts run together.

- [The Z80](z80.md): the processor, its bus cycles, interrupts and waits.
- [Memory and cartridges](cartridges.md): the memory map, the boards and our table of them, and how a board
  with RAM is found. These consoles have no BIOS.
- [The video chip](vdp.md): TI's TMS9918A, and the TMS9929A for PAL.
- [The sound chip](psg.md): TI's SN76489AN, and how its READY holds the Z80.
- [Controllers](controllers.md): the pads, their ports and the pause button.
- [The SC-3000](sc-3000.md): what it adds to the SG-1000, and how it decodes its ports.
- [The SC-3000's keyboard](keyboard.md): its 8255 PPI, the matrix of keys and joysticks, and the keys of the
  player's keyboard.
