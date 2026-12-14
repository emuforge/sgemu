# Savestates

sgemu supports full-machine savestates at the end of any frame, exposed through
`Console::save_state` and `Console::load_state` (`crates/sgemu-core/src/lib.rs`). The standalone
app provides ten slots per game (`F2` save, `F4` load, `F6`/`F7` select slot) with thumbnail
pictures and `--state N|FILE` startup support.

## File wrapper and compression

Standalone slot files (`states/<game id>/slotN.state`) are wrapped by `forge_state::pack` and
unpacked by `forge_state::unpack`:

- **Magic:** 8-byte prefix `EMUFORG\x01`.
- **Header section:** `FILE` (version 1) containing the emulator name (`"sgemu"`), the game's
  SHA-1 ID string, and a 64-bit FNV-1a checksum of the raw core state payload.
- **Payload:** uncompressed little-endian, unpadded `forge-state` byte stream produced directly by
  `Console::save_state`.

Raw core bytes passed directly through libretro or `forge-c` omit the `EMUFORG\x01` / `FILE`
wrapper and start directly at the `SGCO` section.

## Ordered `forge-state` sections

Every section starts with a 4-byte ASCII tag, a 32-bit little-endian version, and a 32-bit byte
length. `Console::state` writes and reads nested sections in a fixed order:

| Order | Nesting | Tag | Current version | Owning crate | Contents |
|---|---|---|---|---|---|
| 1 | root | `SGCO` | 1 | `sgemu-core` | Top-level console container wrapping CPU, bus, and `pause_held` (`/NMI` edge latch) |
| 2 | inside `SGCO` | `Z80 ` | 1 | `forge-z80` | All Z80 main/alternate/index registers, `PC`, `SP`, `I`, `R`, `MEMPTR`, `IFF1`/`IFF2`, interrupt mode, `halted`, pending NMI/EI state, and cycle counter |
| 3 | inside `SGCO` | `SGBS` | 2 (reads 1) | `sgemu-core` | Console work RAM (`[u8; 0x800]`), cartridge board RAM (`Vec<u8>`), nested `VDP ` and `SN76`; v2 adds SC-3000 8255 PPI (`control` byte and 3-port `latch` array) |
| 4 | inside `SGBS` | `VDP ` | 1 | `forge-tms9918` | TMS9918A/TMS9929A video standard check, 16 KiB VRAM, 8 registers, status byte, address/latch/read-ahead buffer, queued VRAM writes, VDP clock `time`, active scanline shift/sprite state, and rendered framebuffer |
| 5 | inside `SGBS` | `SN76` | 1 | `forge-sn76489` | TI SN76489AN chip kind, tone/noise counters, volumes, LFSR state, stereo panning, latched channel, and sample clock |

Not stored in a savestate: currently held controller buttons and SC-3000 keyboard keys (those are
per-frame input), the last frame's generated audio buffer, unanswered cartridge-slot write counts
used by `sgemu-lab` board discovery, and app-level post-processing settings (palette preset,
overscan crop, sprite-limit override, virtual keyboard overlay state). On a successful load,
`apps/sgemu` resets the SC-3000 virtual keyboard overlay state.

## Save and load protocol

### Saving

1. `Console::save_state` creates a `StateIo::save()` stream and serializes `SGCO` and all nested
   sections in order.
2. In standalone mode, `forge-app` wraps the bytes with `forge_state::pack("sgemu", game_id, &raw)`
   and saves the slot thumbnail (`slotN.bmp`).

### Loading

1. In standalone mode, `forge_state::unpack` verifies the `EMUFORG\x01` magic, emulator name,
   game ID, and FNV-1a checksum before calling the core.
2. `Console::load_state` validates section framing with `forge_state::check(state)` and verifies
   that the root section tag is `SGCO`.
3. Deserialization runs into a cloned `Console` (`let mut loaded = self.clone()`). Inside `VDP `,
   loading checks that the saved NTSC/PAL video standard matches the running console and validates
   internal invariants.
4. If any section fails (truncated bytes, mismatched tag, unsupported newer version, or mismatched
   video standard), `load_state` returns an error and leaves the live console untouched.
5. On success, `*self = loaded`, and `apps/sgemu` resets the SC-3000 virtual keyboard overlay.

## Versioning and layout-test rules

- **Backward-compatible sections:** Adding a new field appends it to the end of its section under
  an incremented version number while keeping read support for older versions (for example, `SGBS`
  v2 reads v1 states by initializing the 8255 PPI to its reset default `Ppi::default()`).
- **Layout-pinning tests:** `StateIo::probe()` pins the exact serialized shape hash so unversioned
  layout drift fails CI immediately:
  - `sgemu_core::tests::the_layout_of_a_state_is_sgco_1_with_sgbs_2` (`crates/sgemu-core/src/lib.rs`)
    checks the complete shape hash of `SGCO` v1 + `SGBS` v2 (including all nested chip sections)
    on both SG-1000 and SC-3000.
  - `ppi::tests::...` (`crates/sgemu-core/src/ppi.rs`) pins the PPI sub-layout.
  - `sgemu-dev reload` and `sgemu-lab steady` verify that loading savestates mid-run reproduces
    identical RAM, picture, sound, and state hashes on all subsequent frames.

## Limitations

- **Video standard and cartridge board must match:** A savestate requires the same NTSC/PAL region
  and cartridge board RAM size as the running machine; incompatible states are rejected cleanly.
- **No separate battery save files:** Because no supported SG-1000/SC-3000 cartridge uses
  battery-backed RAM, board RAM (such as The Castle's 8 KiB RAM or Sega BASIC's 32 KiB RAM) is
  stored directly inside `SGBS`.
