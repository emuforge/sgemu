# Status

What works today, and what does not. `ROADMAP.md` says what comes next.

Games run. In a random sample of 30 SG-1000 cartridges from all regions (and 12 chosen ones), all
showed their title screens and went into play, with `sgemu-dev` pressing buttons. No full run of the
library has been made yet. The app runs in real time with sound.

- **The Z80** passes SingleStepTests' 1,604,000 cases and all of z80test (`docs/hw/z80.md`).
- **The video chip** has all its modes and sprites, timed to the dot as far as documents say
  (`docs/hw/vdp.md`).
- **The sound chip** has both kinds of noise and TI's READY wait (`docs/hw/psg.md`).

## Commandments not kept yet

[What every core has to have](https://github.com/emuforge/harness/blob/main/guides/commandments.md),
and what is missing here. Take a row out when a test shows that it is kept.

| | Missing |
|---|---|
| 1 | the C API and libretro modes are forge-app's, and have not been tried |
| 4 | not tested with a gamepad by a person yet |
| 7 | determinism is by design, and not yet checked by a test that runs a game twice |
| 8 | no speed standard yet |
| 9 | no lab and no published results yet; the app has not been tested as a player sees it |

## Known gaps

- **Boards:** our table has one board so far (The Castle). The others are ROM only until the lab finds
  which ones have RAM. The Taiwanese RAM adapters are not documented in what we read.
- **SC-3000:** its keyboard (an 8255 PPI) is not there yet.
- **Othello Multivision:** its keypad and ports are not documented in what we read.
- Guesses are marked "guess" in the code: what an address with nothing on it reads, what the bus holds
  when an interrupt is acknowledged, RAM at power on.
