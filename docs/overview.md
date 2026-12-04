# SG-1000 games

sgemu plays games for Sega's SG-1000, SG-1000 II and SC-3000. It is being written: [Status](status.md)
says what works.

## Where it comes from

sgemu is **our own implementation, written from public documentation and tests**, and not a port of
another emulator. It rests on the research of **Charles MacDonald** (his SC-3000H hardware notes),
**SMS Power!** and its contributors, **Texas Instruments**' and **Zilog**'s data sheets and manuals,
**Sean Young**, **Patrik Rak**, **Maxim** and others. [The credits](../ATTRIBUTION.md) say what each
did.

## What we added

- **Its chips are crates of their own** (the Z80, the TMS9918A and the SN76489), shared with msemu,
  exact to each bus cycle and drawn and played lazily to the exact dot and step.
- **No BIOS:** the SG-1000 needs none.
