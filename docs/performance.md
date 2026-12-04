# Performance

sgemu is built to be cheap from the start, as the
[from-scratch guide](https://github.com/emuforge/harness/blob/main/guides/from-scratch.md#how-it-is-built) asks:
**each part is left alone until something could see it, and then it catches up exactly.** What it puts out is
the same as running every part one step at a time, to the last dot and sample, and a test in each chip's crate
compares the two. No shortcut knows any game, and none needs a setting or a kind of CPU. It is all safe Rust,
with no threads and no allocation while it runs.

## How the core is kept cheap

| What is done | Why the result is the same |
|---|---|
| **The video chip runs late.** It draws only when the Z80 reaches it through a port, and at the end of the frame | Every read of it catches it up first, and `/INT` is answered from the time that the frame flag is due, without drawing ([Architecture](architecture.md#what-runs-late-and-why-nothing-can-see-it)) |
| **It draws in spans:** a whole line at once where no access falls in it, and the border lines below the picture in one step | The spans give the same dots, reads and state as dot by dot. A test in `forge-tms9918` (`tests/timing.rs`) compares both over random accesses |
| **The sound chip runs late and in batches.** Where no counter reaches zero and the noise does not shift, many steps are made at once | A test in `forge-sn76489` makes the same writes in one batch, in many and step by step, and compares the samples |
| **A halted Z80 skips** to the first cycle where `/INT` could go low, in one step, and counts its NOPs in R | A test in `forge-z80` runs a halted CPU NOP by NOP and skipping, with interrupts at many times |
| **The Z80 runs whole instructions,** and tells the bus of each access with its T-state | Only an access can reach another part, and it carries its own time |
| **Input is taken once a frame,** and the SC-3000's matrix is made then | The buttons and keys do not change within a frame |

Not done, as nothing has counted a need for it yet: frames without a picture or sound, and passing loops
that wait for the frame's interrupt.

## How fast the core is

**Measured** with `sgemu-dev run GAME --frames 5000` in a release build of `43d7b6d` (forge `0a2604a`), which
times only the frames: the core's own work, with the picture as colour numbers and the sound as samples, and
nothing shown or played. Each ran from power on, with `--plays` pressing buttons, but for the SC-3000, where
nothing was pressed. Two rounds, one after the other.

The computer: an **AMD Ryzen 9 5950X**, Linux, the `powersave` governor. **Other work was running at the same
time** (a load average of about 8 to 10 on 32 threads), so these numbers can be lower than on a quiet machine.

| Run | Machine | Board | Frames a second, round 1 | Round 2 | Time for a frame |
|---|---|---|---|---|---|
| Champion Golf (Japan) (Rev 1) | SG-1000, NTSC | ROM | 6,517 | 6,630 | 0.15 ms |
| Bank Panic (Japan) | SG-1000, NTSC | ROM | 6,063 | 6,374 | 0.16 ms |
| The Castle (Japan) | SG-1000, NTSC | RAM at $8000 | 5,965 | 6,062 | 0.17 ms |
| Congo Bongo (Japan) | SG-1000, PAL | ROM | 5,476 | 5,516 | 0.18 ms |
| BASIC Level III (Europe, Australia, New Zealand) | SC-3000, NTSC | RAM at $8000 | 5,180 | 5,141 | 0.19 ms |
| Congo Bongo (Japan) | SG-1000, NTSC | ROM | 5,146 | 5,104 | 0.20 ms |

So the core runs at **85 to 110 times the console's speed** on this machine, on one thread. A PAL frame has 313
lines in place of 262, but the 51 more are border, where the video chip passes each line's quiet dots in one
step.

**What this does not show:** how fast it is on modest hardware, which was not tried; the whole app in use,
from the core to the screen, with the picture shown, the sound played and input read, which is **not measured
yet**; and how it compares with other builds, as there is no earlier build to compare with and no speed
standard yet. Each number is one run of 5,000 frames (83 seconds of an NTSC console), and the two rounds differ
by up to 5%.

To measure it again:

```
cargo build --release -p sgemu-dev
target/release/sgemu-dev run GAME.zip --frames 5000 --plays          # add --pal or --sc3000
```
