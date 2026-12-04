# Attribution

**sgemu is our own implementation, written from public documentation and tests,** and not a port of
an emulator. This code is MPL-2.0 (`COPYING`). It is not called a clean room: AI agents wrote it with a
person, and what they learned in their training cannot be ruled out. The way it is made is in
[the harness](https://github.com/emuforge/harness/blob/main/guides/from-scratch.md).

It rests on the research of many people. They have no part in sgemu: please report its problems here,
and not to them. Each chip crate's `README.md` names what that chip rests on, in more detail.

## Not used

- The source of any other emulator of the SG-1000, SC-3000, Master System, Game Gear, ColecoVision or
  MSX, or of a Z80, TMS9918 or SN76489 inside one, in any language, HDL too.
- The console maker's manuals and development kits, which are confidential, and documents of unstated
  origin that look like them.
- The console maker's ROMs and firmware, and disassemblies of them. The SG-1000 and SC-3000 have none
  that a cartridge needs.
- Lists of boards for each game from other emulators. The table of boards is our own, from what games
  do in our lab.

## Documents and measurements

- **Charles MacDonald**, "Sega SC-3000H hardware notes" (2004, on SMS Power!): the memory map, how the
  ports are decoded, the keyboard and joysticks, the clocks, `/WAIT` on the sound chip (his section 7), and what an
  address with nothing on it reads. His terms ask for this credit, and that his document is neither
  copied to another site nor linked to directly.
- **SMS Power!** and its contributors (<https://www.smspower.org/Development/Index>): the SG-1000's I/O
  port map, memory map, joypads and pause button pages.
- **Texas Instruments**: the TMS9918A/TMS9928A/TMS9929A data manual, and the SN76489 data sheet.
- **Zilog**: the Z80 CPU user manual.
- **Sean Young**, "The Undocumented Z80 Documented"; **boo_boo and Vladimir Kladov** on MEMPTR;
  **Patrik Rak**'s research on the Q register and SCF/CCF.
- **Maxim** and others on SMS Power!: the SN76489's noise register and its variants.
- **Karl Guttag**, one of the TMS9918's designers, for what he published about it.

## Test data and programs

- **SingleStepTests' Z80 set** (MIT, commit `ebe1875`; not in this repository): each instruction with every bus cycle. It was made by translating
  another emulator's Z80, so it checks consistency, and Zilog's manual, the documents above and z80test
  decide where they differ.
- **Patrik Rak's z80test** 1.2a (MIT): expected values measured on a real Z80. Its six `.tap` files are in
  forge's `crates/forge-z80/tests/data/z80test/`, with its license beside them, and run in every check of
  forge.

The chip crates' `README.md` files, in forge, name the exact commits and what each test covers.

## In the app

The app is forge's ([forge-app](https://github.com/emuforge/forge)), with what it is built from:

- The menu's font is from `font8x8` by Daniel Hepper, in the public domain.
- **The `pulseaudio` crate** by Colin Marc, MIT, makes and reads the messages for PulseAudio and PipeWire,
  in forge's sound on Linux: <https://github.com/colinmarc/pulseaudio-rs>.
- The gamepad mappings that `gilrs` has are from the SDL game controller database.
- This software is based in part on the work of the Independent JPEG Group (through the
  `jpeg-encoder` crate, which writes screenshots).
- `sha1_smol` by Armin Ronacher (BSD-3-Clause) makes the SHA-1 that names a cartridge.
