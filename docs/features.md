# Features

sgemu has the
[base](https://github.com/emuforge/harness/blob/main/guides/commandments.md#the-base)
that every emuforge core has, and emulates the SG-1000's and SC-3000's hardware. **State** is
*done*, *started*, *planned*, *to be surveyed*, or *not for this console* with the reason.

## The base

The app is forge's `forge-app`, so most of the base is forge's, and the same as in every emuforge app. It
has not been tested with sgemu as a player sees it yet ([Status](status.md#the-app)).

| Feature | State |
|---|---|
| One binary with standard wrapping: standalone, `--core`, C API and libretro | started: standalone and `--core` from forge-app, and the libretro core as a second library (`apps/sgemu-libretro`), from forge's adapter. The C API is not built |
| A game from its file on the command line, and the base's options | done, from forge-app: `.sg`, `.sc`, and `.zip` with one of them |
| The menu overlay, from forge: pause, savestates, controls, settings, reset and quit | done, from forge-app. Reset is the SC-3000's RESET key; the SG-1000 has no reset button, so the menu turns it off and on |
| Window and fullscreen, aspect ratio, VSync, frame rate on screen, screenshots | done, from forge-app |
| Sound and volume | done, from forge-app |
| Gamepads on every port, plugged in at any time, and the keyboard | done, from forge-app: two pads, and on the SC-3000 the player's keyboard as its keyboard |
| Standard button mapping, with every control able to be mapped again | done, from forge-app: directions, button 1, button 2 and pause ([controllers](hw/controllers.md#in-the-app)) |
| The console's own saves | not for this console: no board in the table has a battery |
| Ten savestate slots for each game, with pictures, and starting from a state | done: forge-app's slots, with the core's savestates |
| Settings kept between runs, and changed while a game runs | done, from forge-app. Its two settings, the machine and the region, wait for a reset, as they are which console it is |
| Rewind and fast forward, from forge | started: fast forward, from forge-app. forge has no rewind yet |
| 3D picture options | not for this console: it draws in 2D |
| Widescreen | not for this console: it has no setting of its own for it |
| Rumble | not for this console: its controllers have none |
| Disc speed | not for this console: it has no drive |
| A choice of CPU | not for this console: there is one way to run its Z80 |
| Host performance profile | not for this console: it needs little of the machine ([Performance](performance.md)) |

## The console's hardware

| Hardware | State |
|---|---|
| Files: `.sg` and `.sc`, the ROM as it is, with no header | done |
| NTSC (TMS9918A) and PAL (TMS9929A) | done |
| The SG-1000 and SG-1000 II | done |
| The SC-3000: its 2 KB of RAM and its port decoding | done ([the SC-3000](hw/sc-3000.md)) |
| ROM boards, up to 48 KB | done ([memory and cartridges](hw/cartridges.md)) |
| Boards with RAM at $8000, and with 32 KB and the console's RAM off | done, from our own table |
| Boards with banks, and the RAM adapters sold in Taiwan | to be surveyed: not documented in what we read |
| Pads and the pause button | done ([controllers](hw/controllers.md)) |
| The SC-3000's keyboard and joysticks, on its 8255 PPI | done ([the keyboard](hw/keyboard.md)) |
| The Othello Multivision's keypad | planned, when its ports are documented |
| The SC-3000's cassette and printer | planned |
| The SK-1100 keyboard for the SG-1000 II | planned |
| The SF-7000 disk drive | to be surveyed |
| The drawing tablet (Terebi Oekaki) | to be surveyed |

## Extras

Everything else is an
[extra](https://github.com/emuforge/harness/blob/main/guides/commandments.md#extras):
an optional crate that plugs in. The plug points that sgemu has are named here.
There are none yet. The core gives its picture as colour numbers with the palette, and its sound as
samples, which is where a filter or a shader would start. Playing back movies to test the core is the lab's
work.
