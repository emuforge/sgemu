# Development

You need the Rust toolchain that `rust-toolchain.toml` names.

```
cargo build --release
cargo test --workspace
tools/check.sh          # everything CI runs; before every push
tools/check.sh clippy   # only one of its parts: format, clippy, tests, licenses or markdown
```

`tools/check.sh` also needs two tools:

```
cargo install --locked cargo-deny
cargo install --locked --git https://github.com/emuforge/forge forge-docs
```

## Playing

```
cargo build --release
target/release/sgemu GAME.zip          # a .sg or .sc file, or a .zip with one in it
```

## Without a window

`sgemu-dev` runs the core alone. It only reads games.

```
target/release/sgemu-dev run GAME.zip --frames 3000 --plays   # time, the picture's hash, and the writes to the slot
target/release/sgemu-dev shot GAME.zip --at 600,1800 --out g  # pictures as g-600.ppm and g-1800.ppm
```

`run` also prints `unanswered`: the writes to each 8 KB of the cartridge's slot that nothing on its
board took. A game that writes there again and again has RAM on its board, which goes into the table
in `crates/sgemu-core/src/cartridge.rs` with what was seen.

The app runs on a hidden display with Weston's headless backend. With its GL renderer, the app on
this machine waited for ever; with `--renderer=pixman` it runs, but its screenshots are black. So
pictures for checks come from `sgemu-dev shot`.

## Test data

Some tests read data that is not in the repository, from the folder that `SEGA8_TESTS` names. Without
it, they say "Not run" and pass. SingleStepTests' Z80 set goes in `$SEGA8_TESTS/z80` (commit
`ebe1875`, only `LICENSE`, `README.md` and `v1/`):

```
SEGA8_TESTS=... cargo test --release -p chip-z80
```

## This documentation

It is the Markdown in `docs/`, and emuforge.org makes the pages. The harness says
[how it is written](https://github.com/emuforge/harness/blob/main/guides/documentation.md).
