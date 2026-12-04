# sgemu

A SG-1000 and SC-3000 emulator core in Rust, part of [emuforge](https://emuforge.org). These pages are for
people who build it and work on it, and for those who want to know how the console works.

**About sgemu**

- [Status](status.md): what works today
- [Features](features.md): the base and the console's hardware, and what is there
- [How it was made](how-it-was-made.md): how agents and a person wrote it from public documents and tests,
  and what that can show
- [Development](development.md): how to build, check and test it

**How it works**

- [Architecture](architecture.md): its parts, their clocks, how a frame goes, how the parts talk to each
  other, and what runs late
- [Performance](performance.md): how the core is kept cheap, and how fast it is
- [The hardware](hw/README.md): a page for each part of the console
  - [The Z80](hw/z80.md), [memory and cartridges](hw/cartridges.md)
  - [The video chip](hw/vdp.md) and [the sound chip](hw/psg.md)
  - [Controllers](hw/controllers.md), [the SC-3000](hw/sc-3000.md) and [its keyboard](hw/keyboard.md)
