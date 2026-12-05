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
| **The video chip runs late.** It draws only when a register is written, the status is read, and at the end of the frame. A write to its memory waits in a queue and goes in when the drawing reaches the write's time; a read takes the byte that memory holds after the writes before it | The drawing sees each write from its own dot on, as before. Every read of the status catches it up first, and `/INT` is answered from the time that the frame flag is due, without drawing ([Architecture](architecture.md#what-runs-late-and-why-nothing-can-see-it)) |
| **It draws in spans:** a whole line at once where no access falls in it, the border lines below the picture in one step, and the rest of a line as one span, with each timed read at its dot and the dots between them drawn at the next load of the shift register | Only a load changes what the dots show. A test in `forge-tms9918` (`tests/timing.rs`) compares drawing late with drawing dot by dot over random accesses, and a unit test compares spans of every length with one dot at a time in each mode |
| **A column's 8 dots at once:** the pattern's two colours are worked out once, all 8 dots come from one multiply (`forge-planar`), and the sprites are looked at only where the line has any of their dots | `forge-planar`'s tests compare it with each bit alone, for every pattern and pair of colours |
| **The sound chip runs late and in batches.** Where no counter reaches zero and the noise does not shift, many steps are made at once | A test in `forge-sn76489` makes the same writes in one batch, in many and step by step, and compares the samples |
| **The Z80 asks for `/INT` only when it can be low,** from the time that the video chip gives, or after a write, a port access or an interrupt; a halted Z80 skips to that time in one step, and counts its NOPs in R | Before that time the line is high. Tests in `forge-z80` run both ways and compare the CPU, every access and memory |
| **The Z80 runs whole instructions,** and tells the bus of each access with its T-state | Only an access can reach another part, and it carries its own time |
| **Input is taken once a frame,** and the SC-3000's matrix is made then | The buttons and keys do not change within a frame |

Not done, as nothing has counted a need for it yet: frames without a picture or sound, and passing loops
that wait for the frame's interrupt.

### How it was checked

Each change was compared with the build before it, frame by frame, with forge's `tools/builds.py`
([Development](development.md#comparing-two-builds)): the RAM, the picture, the sound and the whole state
of every frame of 3,000, with buttons pressed (`--plays`), for all 240 cartridges of the No-Intro
SG-1000 set. Every frame was the same. `reload`, which loads states in the middle of runs, found no
difference. The core's tests and the test programs pass.

## How fast the core is

The CPU time of a frame (`sgemu-dev run GAME --frames 5000 --plays`), with commit `d4ac1f3`'s core (on
forge `fb2cf8a`) and this one's (on forge `79785d0`), timed in turns on one CPU by forge's `builds.py
times`, the lowest of two rounds. An **AMD Ryzen 9 5950X**, on 2026-12-05, with little else running (a
load of about 1 on its 32 threads):

| Run | Before | After | Of the old time |
|---|---|---|---|
| Flicky (Japan) (Rev 1) | 305 µs | 179 µs | 0.59 |
| Girl's Garden (Japan, Australia) | 225 µs | 129 µs | 0.57 |
| Bank Panic (Japan) | 148 µs | 73 µs | 0.49 |
| Champion Golf (Japan) (Rev 1) | 142 µs | 77 µs | 0.54 |
| Congo Bongo (Japan) | 182 µs | 114 µs | 0.62 |

Over the five, the core takes **0.56 of its old time**. A frame of the console is 16.7 ms, so the core
needs about one hundredth of one core of this machine for real time. Games that write the video chip's
memory while the picture is drawn, as Flicky does, still cost the most: each write splits a line.

### The app in use

The whole app (all its threads, the kernel's time too) on a Wayland desktop with an Intel Arc A750,
*Flicky* from power on without buttons, at volume 0, for 21 seconds at normal speed. The old and the new
app in turns, twice, on the same day and machine:

| | Before | After |
|---|---|---|
| % of one CPU core | 4.86 and 4.76 | 3.81 and 3.76 |

What is left is mostly the app's own work for each frame, which forge-app does for every emulator:
showing the picture, the window and the sound.

**What this does not show:** how fast it is on modest hardware, which was not tried, and the app with
sound played or in play. Each number is the lowest of two runs of 5,000 frames.

To measure it again:

```
cargo build --release -p sgemu-dev
target/release/sgemu-dev run GAME.zip --frames 5000 --plays          # add --pal or --sc3000
```
