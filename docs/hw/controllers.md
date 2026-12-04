# Controllers

The SG-1000 has two joypad ports, each for a pad with four directions and two buttons, and a **pause button**
on the console itself. The SC-3000 has two joystick ports with the same pads, read through its keyboard's
matrix, and a RESET key where the pause button would be. In sgemu, the pads are
`crates/sgemu-core/src/input.rs`, and the SC-3000's side is [the keyboard](keyboard.md).

## Where the facts are from

- **SMS Power!'s "I/O port map (SG-1000)"**: joypad 1 on the even and joypad 2 on the odd ports from $C0 to
  $FF. Its **"Joypad"** page: every button reads 0 while it is pressed.
- **SMS Power!'s "Peripheral Ports"** page: the bits of ports $DC and $DD on the Master System, whose pads are
  the same.
- **Charles MacDonald, "Sega SC-3000H hardware notes"** (2004), section 5: row 7 of the SC-3000's matrix,
  which has the same bits. The two documents agree.
- **SMS Power!'s "Pause Button"** page: the Master System's pause button is on the Z80's `/NMI`.
- **What games do:** SG-1000 games have their pause code at $0066, where `/NMI` goes.

## The ports

| Port | Bit 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| even, $C0–$FE ($DC) | pad 1 up | pad 1 down | pad 1 left | pad 1 right | pad 1 button 1 | pad 1 button 2 | pad 2 up | pad 2 down |
| odd, $C1–$FF ($DD) | pad 2 left | pad 2 right | pad 2 button 1 | pad 2 button 2 | 1 | 1 | 1 | 1 |

A bit is 0 while its button is held. Bits 4 to 7 of the odd port have nothing on them in what was read, and
read 1 (guess: as the pull-ups that the SC-3000's PPI has). The pads cannot be written.

**Step by step,** with pad 1's right and button 2 held, and nothing on pad 2:

1. The front end gives the core both pads' buttons for the next frame (`Console::run_frame`).
2. The game reads port $DC with `IN A,($DC)`. On the SG-1000, A7 and A6 are both high, so the joypads answer,
   and A0 is low, so it is the even port.
3. Right is bit 3 and button 2 is bit 5: `1101 0111`, $D7. Pad 2's up and down, in bits 6 and 7, are 1.
4. On the SC-3000 the same read reaches its PPI, which gives row 7 of the matrix: the same byte
   ([the SC-3000](sc-3000.md#how-an-sg-1000-game-sees-it)).

The buttons change only between frames: the core takes them once for each frame.

## The pause button

**It is on `/NMI`:** pressing it makes an edge, and the Z80 goes to $0066 after the instruction that it is
in ([the Z80](z80.md#interrupts)). sgemu makes the NMI when it is pressed, and nothing when it is let go
(guess: the same as for the SC-3000's RESET key). Only player 1's pause button counts, as the console has
one. Nothing reads it on a port.

## In the app

The app gives forge-app the pad as seven buttons, by position as on the console's own controller. Every one
of them can be mapped again in the menu.

| SG-1000 | Gamepad | Keyboard |
|---|---|---|
| directions | the d-pad or the left stick | the arrows, or W A S D |
| button 1 (left) | the bottom button | Z |
| button 2 (right) | the right button | X |
| pause | start | Enter |

On the SC-3000, the player's keyboard is its keyboard, and Enter is only its CR key there. The pause button
and F9 are its RESET key ([the keyboard](keyboard.md#the-keys-of-the-players-keyboard)).

## Not there

- **The Othello Multivision's keypad:** its ports are not documented in what we read. sgemu runs its games
  as SG-1000 cartridges, with the pads.
- **The drawing tablet** (Terebi Oekaki) and any other device.
